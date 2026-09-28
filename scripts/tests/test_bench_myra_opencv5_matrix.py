from __future__ import annotations

import argparse
import csv
import io
import importlib.util
import os
import pathlib
import platform
import sys
import tempfile
import unittest
from unittest import mock


SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "bench-myra-opencv5-matrix.py"
TEST_MANIFEST_SHA256 = "a" * 64
SPEC = importlib.util.spec_from_file_location("bench_myra_opencv5_matrix", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
matrix = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = matrix
SPEC.loader.exec_module(matrix)


class OpenCvIntentCliTests(unittest.TestCase):
    def parse(self, *arguments: str) -> argparse.Namespace:
        argv = [str(SCRIPT), *arguments]
        with mock.patch.object(sys, "argv", argv):
            return matrix.parse_args()

    def assert_parse_error(self, *arguments: str) -> None:
        argv = [str(SCRIPT), *arguments]
        with (
            mock.patch.object(sys, "argv", argv),
            mock.patch.object(sys, "stderr", io.StringIO()),
            self.assertRaises(SystemExit) as raised,
        ):
            matrix.parse_args()
        self.assertEqual(2, raised.exception.code)

    def test_requires_an_explicit_opencv_mode(self) -> None:
        self.assert_parse_error()

    def test_rejects_reuse_and_fresh_intent_together(self) -> None:
        self.assert_parse_error(
            "--reuse-opencv-from",
            "/tmp/canonical-opencv",
            "--reuse-opencv-manifest-sha256",
            TEST_MANIFEST_SHA256,
            "--fresh-opencv-intent",
            "full-matrix-seal",
        )

    def test_accepts_each_fresh_intent_and_records_it(self) -> None:
        for intent in matrix.FRESH_OPENCV_INTENTS:
            with self.subTest(intent=intent):
                args = self.parse("--fresh-opencv-intent", intent)
                self.assertIsNone(args.reuse_opencv_from)
                self.assertEqual(intent, args.fresh_opencv_intent)
                self.assertEqual(intent, matrix.opencv_execution_intent(args))

    def test_reuse_records_canonical_reuse_intent(self) -> None:
        args = self.parse(
            "--reuse-opencv-from",
            "/tmp/canonical-opencv",
            "--reuse-opencv-manifest-sha256",
            TEST_MANIFEST_SHA256,
        )
        self.assertEqual(
            pathlib.Path("/tmp/canonical-opencv").resolve(),
            args.reuse_opencv_from,
        )
        self.assertEqual(
            TEST_MANIFEST_SHA256,
            args.reuse_opencv_manifest_sha256,
        )
        self.assertIsNone(args.fresh_opencv_intent)
        self.assertEqual(
            matrix.CANONICAL_REUSE_INTENT,
            matrix.opencv_execution_intent(args),
        )

    def test_route_sidecar_is_explicit_and_off_by_default(self) -> None:
        default = self.parse(
            "--reuse-opencv-from",
            "/tmp/canonical-opencv",
            "--reuse-opencv-manifest-sha256",
            TEST_MANIFEST_SHA256,
        )
        enabled = self.parse(
            "--reuse-opencv-from",
            "/tmp/canonical-opencv",
            "--reuse-opencv-manifest-sha256",
            TEST_MANIFEST_SHA256,
            "--route-sidecar",
        )
        self.assertFalse(default.route_sidecar)
        self.assertTrue(enabled.route_sidecar)

    def test_reuse_requires_a_valid_manifest_trust_anchor(self) -> None:
        self.assert_parse_error("--reuse-opencv-from", "/tmp/canonical-opencv")
        self.assert_parse_error(
            "--reuse-opencv-from",
            "/tmp/canonical-opencv",
            "--reuse-opencv-manifest-sha256",
            "not-a-sha256",
        )

    def test_fresh_mode_rejects_a_reuse_manifest_trust_anchor(self) -> None:
        self.assert_parse_error(
            "--fresh-opencv-intent",
            "full-matrix-seal",
            "--reuse-opencv-manifest-sha256",
            TEST_MANIFEST_SHA256,
        )

    def test_rust_target_cpu_is_explicit_and_restricted(self) -> None:
        default = self.parse(
            "--reuse-opencv-from",
            "/tmp/canonical-opencv",
            "--reuse-opencv-manifest-sha256",
            TEST_MANIFEST_SHA256,
        )
        native = self.parse(
            "--reuse-opencv-from",
            "/tmp/canonical-opencv",
            "--reuse-opencv-manifest-sha256",
            TEST_MANIFEST_SHA256,
            "--rust-target-cpu",
            "native",
        )
        self.assertEqual("default", default.rust_target_cpu)
        self.assertEqual("native", native.rust_target_cpu)
        self.assert_parse_error(
            "--reuse-opencv-from",
            "/tmp/canonical-opencv",
            "--reuse-opencv-manifest-sha256",
            TEST_MANIFEST_SHA256,
            "--rust-target-cpu",
            "haswell",
        )

    def test_rust_build_environment_encodes_explicit_cpu_and_rejects_ambient_flags(
        self,
    ) -> None:
        target = pathlib.Path("/tmp/eidos-target")
        default = argparse.Namespace(
            cargo_target_dir=target,
            rust_target_cpu="default",
        )
        native = argparse.Namespace(
            cargo_target_dir=target,
            rust_target_cpu="native",
        )
        with mock.patch.dict(os.environ, {}, clear=True):
            default_env = matrix.rust_build_environment(default)
            native_env = matrix.rust_build_environment(native)
        self.assertEqual(str(target), default_env["CARGO_TARGET_DIR"])
        self.assertNotIn("CARGO_ENCODED_RUSTFLAGS", default_env)
        self.assertEqual(
            "-C\x1ftarget-cpu=native",
            native_env["CARGO_ENCODED_RUSTFLAGS"],
        )

        for variable in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"):
            with (
                self.subTest(variable=variable),
                mock.patch.dict(os.environ, {variable: "-Copt-level=3"}, clear=True),
                self.assertRaisesRegex(SystemExit, "must be unset"),
            ):
                matrix.rust_build_environment(default)


class ReuseEvidenceTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.temporary.name)
        self.evidence = self.root / "evidence"
        self.current_source = self.root / "current/tools/myra_ops_opencv5_matrix.cpp"
        self.input = self.root / "Myra.jpg"
        self.input.parent.mkdir(parents=True, exist_ok=True)
        self.input.write_bytes(b"fixture-jpeg")
        self.current_source.parent.mkdir(parents=True, exist_ok=True)
        self.current_source.write_text("// canonical OpenCV runner\n")
        self.args = argparse.Namespace(
            input=self.input,
            samples=2,
            warmup=1,
            min_sample_ms=1.0,
            max_batch=64,
            smoke=False,
            cpu_affinity=None,
        )
        self.cells = (
            ("luma", "threshold_test", "R8", "R8"),
            ("filter", "blur_test", "RGB3", "RGB3"),
        )
        self._write_evidence()
        self.args.reuse_opencv_manifest_sha256 = matrix.sha256(
            self.evidence / "artifacts.sha256"
        )

    def tearDown(self) -> None:
        self.temporary.cleanup()

    def _runner_metadata(self) -> dict[str, str]:
        return {
            "format": "eidos-myra-opencv5-matrix-v2",
            "csv_schema_version": matrix.CSV_SCHEMA_VERSION,
            "heap_counter": "absent",
            "heap_probe": matrix.HEAP_PROBE_DEFINITION,
            "reference_kind_vocabulary": matrix.REFERENCE_KIND_VOCABULARY,
            "implementation": "opencv-5.0.0",
            "runner": "tools/myra_ops_opencv5_matrix.cpp",
            "opencv_version": "5.0.0",
            "opencv_optimized": "true",
            "opencv_threads_requested": "1",
            "opencv_threads_effective": "1",
            "opencl": "false",
            "with_ipp": "true",
            "opencv_ipp": "2026.0.0 [2026.0.0]",
            "samples": "2",
            "warmup_iterations": "1",
            "min_sample_time_ns": "1000000",
            "max_batch": "64",
            "in_place_reset_bank_capacity": str(matrix.IN_PLACE_RESET_BANK_CAPACITY),
            "in_place_batch_timing": matrix.IN_PLACE_BATCH_TIMING,
            "in_place_checksum": matrix.IN_PLACE_CHECKSUM,
            "motion_mask_predicate": "absdiff(myra_luma,shifted_replicate_x1_y1)>8",
            "motion_mask_active_pixels": "12",
            "motion_mask_fnv1a64": "34",
            "motion_highlighter_alpha": "preserved",
            "motion_background_config": (
                "one initialized Myra model plus one shifted-frame update;"
                "average_alpha0.05_threshold16;variance_alpha0.05_mean_alpha0.05_"
                "initial16_sigma3_threshold16;luma_prefer_native;"
                "update_adapt_always;shadow_disabled"
            ),
            "motion_background_reset": (
                "initial model construction excluded;shifted-frame conversion, model "
                "update, and output mask timed"
            ),
            "motion_background_checksum": (
                "output mask after one update;updated floating-point model state is not hashed"
            ),
            "full_matrix_named_operation_variants": str(
                matrix.EXPECTED_FULL_NAMED_OPERATION_VARIANTS
            ),
            "full_matrix_cell_count": str(matrix.EXPECTED_FULL_CELLS),
            "executed_matrix_cell_count": "2",
            "selected_expected_cell_count": "2",
            "exact_expected_cell_set_validated": "true",
        }

    def _rows(self) -> list[dict[str, str]]:
        rows: list[dict[str, str]] = []
        for cell_index, (category, operation, input_format, output_format) in enumerate(
            self.cells
        ):
            for sample in range(self.args.samples):
                rows.append(
                    {
                        "implementation": "opencv-5.0.0",
                        "category": category,
                        "operation": operation,
                        "input_format": input_format,
                        "output_format": output_format,
                        "reference_kind": "opencv_primitive",
                        "semantic_status": "exact_candidate",
                        "semantic_note": f"fixture {operation}",
                        "sample": str(sample),
                        "batch": "1",
                        "elapsed_ns": str(100 + sample),
                        "ns_per_iter": f"{100 + sample}.0",
                        "mpix_per_s": "1.0",
                        "input_width": "2",
                        "input_height": "2",
                        "output_width": "2",
                        "output_height": "2",
                        "checksum": str(1000 + cell_index),
                        **{field: "" for field in matrix.HEAP_FIELDS},
                    }
                )
        return rows

    def _write_evidence(self) -> None:
        (self.evidence / "bin").mkdir(parents=True)
        (self.evidence / "bin/myra_ops_opencv5_matrix").write_bytes(b"binary")
        (self.evidence / "canonical_rgb.ppm").write_bytes(b"P6\n1 1\n255\nrgb")
        (self.evidence / "canonical_luma.pgm").write_bytes(b"P5\n1 1\n255\nl")
        expected_path = self.evidence / "expected_cells.csv"
        with expected_path.open("w", newline="") as target:
            writer = csv.writer(target)
            writer.writerow(matrix.EXPECTED_CELL_FIELDS)
            writer.writerows(self.cells)

        metadata = self._runner_metadata()
        samples_path = self.evidence / "opencv_samples.csv"
        with samples_path.open("w", newline="") as target:
            for key, value in metadata.items():
                target.write(f"# {key}={value}\n")
            writer = csv.DictWriter(target, fieldnames=matrix.HARNESS_FIELDS)
            writer.writeheader()
            writer.writerows(self._rows())

        binary_hash = matrix.sha256(self.evidence / "bin/myra_ops_opencv5_matrix")
        expected_hash = matrix.sha256(expected_path)
        provenance = {
            "format": "eidos-myra-opencv5-matrix-provenance-v2",
            "csv_schema_version": matrix.CSV_SCHEMA_VERSION,
            "reference_kind_vocabulary": matrix.REFERENCE_KIND_VOCABULARY,
            "smoke": "false",
            "input_sha256": matrix.sha256(self.input),
            "samples": "2",
            "warmup": "1",
            "min_sample_ms": "1.0",
            "max_batch": "64",
            "in_place_reset_bank_capacity": str(matrix.IN_PLACE_RESET_BANK_CAPACITY),
            "in_place_batch_timing": matrix.IN_PLACE_BATCH_TIMING,
            "in_place_checksum": matrix.IN_PLACE_CHECKSUM,
            "cpu_affinity": "unset",
            "eidos_profile": "scalar_no_default_features",
            "opencv_version": "5.0.0",
            "opencv_threads": "1",
            "opencv_optimized": "true",
            "opencv_opencl": "false",
            "opencv_with_ipp": "true",
            "opencv_ipp_version": "2026.0.0",
            "matrix_cells": "2",
            "matrix_named_operation_variants": "2",
            "expected_cell_manifest_sha256": expected_hash,
            "expected_cell_manifest_cells": "2",
            "exact_expected_cell_set_validated": "true",
            "uname": str(platform.uname()),
            "cxx": "fixture c++",
            "cell_manifest_source_sha256": "1" * 64,
            "opencv_runner_source_sha256": matrix.sha256(self.current_source),
            "opencv_runner_binary_sha256": binary_hash,
            "compile_cpp": (
                f"c++ -std=c++17 -O3 -DNDEBUG -march=native {self.current_source} "
                f"-o {self.evidence / 'bin/myra_ops_opencv5_matrix'}"
            ),
        }
        reference = {
            "format": "eidos-opencv-reference-v1",
            "opencv_version": "5.0.0",
            "opencv_git_commit": matrix.OPENCV_REFERENCE_COMMIT,
            "opencv_git_tag": "5.0.0",
            "pkg_config_name": "opencv5",
            "build_type": "Release",
            "build_list": "core,imgproc,imgcodecs",
            "parallel_framework": "OpenMP",
            "with_ipp": "true",
            "ipp_version": "2026.0.0",
            "with_opencl": "false",
        }
        provenance_lines = [f"{key}={value}" for key, value in provenance.items()]
        provenance_lines += ["", "[opencv_reference]"]
        provenance_lines += [f"{key}={value}" for key, value in reference.items()]
        provenance_lines += ["", "[opencv_runtime]"]
        provenance_lines += [f"# {key}={value}" for key, value in metadata.items()]
        (self.evidence / "provenance.txt").write_text(
            "\n".join(provenance_lines) + "\n"
        )
        self._refresh_artifact_manifest()

    def _refresh_artifact_manifest(self) -> None:
        names = (
            "provenance.txt",
            "opencv_samples.csv",
            "expected_cells.csv",
            "canonical_rgb.ppm",
            "canonical_luma.pgm",
            "bin/myra_ops_opencv5_matrix",
        )
        (self.evidence / "artifacts.sha256").write_text(
            "".join(
                f"{matrix.sha256(self.evidence / name)}  {name}\n" for name in names
            )
        )

    def test_loads_exact_evidence_and_selects_exact_or_subset(self) -> None:
        evidence = matrix.load_reuse_evidence(
            self.evidence, self.args, self.current_source
        )
        exact_rows, exact_kind = matrix.select_reused_opencv_rows(
            evidence, set(self.cells)
        )
        subset_rows, subset_kind = matrix.select_reused_opencv_rows(
            evidence, {self.cells[0]}
        )
        self.assertEqual("exact", exact_kind)
        self.assertEqual(4, len(exact_rows))
        self.assertEqual("subset", subset_kind)
        self.assertEqual(2, len(subset_rows))
        self.assertEqual({self.cells[0][1]}, {row["operation"] for row in subset_rows})

    def test_materialized_reuse_csv_is_a_truthful_selected_view(self) -> None:
        evidence = matrix.load_reuse_evidence(
            self.evidence, self.args, self.current_source
        )
        rows, selection = matrix.select_reused_opencv_rows(
            evidence, {self.cells[0]}
        )
        output = self.root / "selected-opencv.csv"
        matrix.write_reused_opencv_samples(
            output,
            evidence,
            rows,
            selection=selection,
            selected_cell_count=1,
            selected_expected_sha256="2" * 64,
            normalized_semantic_cells=0,
        )
        metadata = matrix.read_metadata(output)
        self.assertEqual("canonical_opencv_reuse", metadata["sample_origin"])
        self.assertEqual("false", metadata["opencv_execution_this_invocation"])
        self.assertEqual("0", metadata["executed_matrix_cell_count"])
        self.assertEqual("2", metadata["source_executed_matrix_cell_count"])
        self.assertEqual("1", metadata["selected_expected_cell_count"])
        self.assertEqual(
            "eidos-scalar comparison contract",
            metadata["comparison_semantics_origin"],
        )
        self.assertEqual("0", metadata["semantic_declarations_normalized_cells"])
        self.assertEqual(2, len(matrix.read_raw(output)))

    def test_rejects_tampered_binary_even_when_provenance_is_unchanged(self) -> None:
        with (self.evidence / "bin/myra_ops_opencv5_matrix").open("ab") as target:
            target.write(b"tamper")
        with self.assertRaisesRegex(SystemExit, "checksum mismatch"):
            matrix.load_reuse_evidence(self.evidence, self.args, self.current_source)

    def test_rejects_coherently_rewritten_bundle_without_external_anchor_update(
        self,
    ) -> None:
        with (self.evidence / "opencv_samples.csv").open("ab") as target:
            target.write(b"\n")
        self._refresh_artifact_manifest()
        with self.assertRaisesRegex(SystemExit, "trust-anchor mismatch"):
            matrix.load_reuse_evidence(self.evidence, self.args, self.current_source)

    def test_direct_loader_requires_manifest_trust_anchor(self) -> None:
        missing_anchor = argparse.Namespace(**vars(self.args))
        del missing_anchor.reuse_opencv_manifest_sha256
        with self.assertRaisesRegex(SystemExit, "requires a valid"):
            matrix.load_reuse_evidence(
                self.evidence,
                missing_anchor,
                self.current_source,
            )

    def test_rejects_protocol_drift(self) -> None:
        incompatible = argparse.Namespace(**vars(self.args))
        incompatible.warmup = 2
        with self.assertRaisesRegex(SystemExit, "warmup"):
            matrix.load_reuse_evidence(
                self.evidence, incompatible, self.current_source
            )

    def test_rejects_current_opencv_runner_source_drift(self) -> None:
        incompatible_source = self.root / "different/tools/myra_ops_opencv5_matrix.cpp"
        incompatible_source.parent.mkdir(parents=True)
        incompatible_source.write_text("// changed\n")
        with self.assertRaisesRegex(SystemExit, "runner source is incompatible"):
            matrix.load_reuse_evidence(
                self.evidence, self.args, incompatible_source
            )

    def test_rejects_canonical_input_drift(self) -> None:
        evidence = matrix.load_reuse_evidence(
            self.evidence, self.args, self.current_source
        )
        rgb = self.root / "current.ppm"
        luma = self.root / "current.pgm"
        rgb.write_bytes((self.evidence / "canonical_rgb.ppm").read_bytes())
        luma.write_bytes(b"different")
        with self.assertRaisesRegex(SystemExit, "canonical input mismatch"):
            matrix.validate_reused_canonical_inputs(evidence, rgb, luma)

    def test_rejects_unsafe_artifact_manifest_paths(self) -> None:
        with (self.evidence / "artifacts.sha256").open("a") as target:
            target.write(f"{'0' * 64}  ../escape\n")
        self.args.reuse_opencv_manifest_sha256 = matrix.sha256(
            self.evidence / "artifacts.sha256"
        )
        with self.assertRaisesRegex(SystemExit, "invalid reuse artifact manifest"):
            matrix.load_reuse_evidence(self.evidence, self.args, self.current_source)


class ComparisonSemanticsTests(unittest.TestCase):
    @staticmethod
    def _row(
        implementation: str,
        *,
        semantic_status: str,
        semantic_note: str,
        reference_kind: str = "opencv_primitive_pipeline",
    ) -> dict[str, str]:
        return {
            "implementation": implementation,
            "category": "sharpen",
            "operation": "unsharp_mask",
            "input_format": "R8",
            "output_format": "R8",
            "reference_kind": reference_kind,
            "semantic_status": semantic_status,
            "semantic_note": semantic_note,
            "sample": "0",
            "batch": "1",
            "elapsed_ns": "100",
            "ns_per_iter": "100.0",
            "mpix_per_s": "1.0",
            "input_width": "2",
            "input_height": "2",
            "output_width": "2",
            "output_height": "2",
            "checksum": "123",
        }

    def test_normalizes_only_duplicated_opencv_semantic_fields(self) -> None:
        eidos = [
            self._row(
                "eidos-scalar",
                semantic_status="exact_candidate",
                semantic_note="checksum decides equivalence",
            )
        ]
        opencv = [
            self._row(
                "opencv-5.0.0",
                semantic_status="algorithm_semantics_may_differ",
                semantic_note="legacy conservative declaration",
            )
        ]

        self.assertEqual(
            1, matrix.normalize_opencv_comparison_semantics(eidos, opencv)
        )
        self.assertEqual("exact_candidate", opencv[0]["semantic_status"])
        self.assertEqual("checksum decides equivalence", opencv[0]["semantic_note"])
        summary = matrix.summarize_cells(eidos, opencv, 1)
        self.assertEqual("exact_checksum", summary[0]["equivalence_status"])

    def test_rejects_reference_kind_disagreement(self) -> None:
        eidos = [
            self._row(
                "eidos-scalar",
                semantic_status="exact_candidate",
                semantic_note="checksum decides equivalence",
            )
        ]
        opencv = [
            self._row(
                "opencv-5.0.0",
                semantic_status="exact_candidate",
                semantic_note="checksum decides equivalence",
                reference_kind="opencv_primitive",
            )
        ]

        with self.assertRaisesRegex(SystemExit, "reference-kind declaration mismatch"):
            matrix.normalize_opencv_comparison_semantics(eidos, opencv)


class HeapPassTests(unittest.TestCase):
    KEY = ("luma", "box_blur_3x3", "R8", "R8")

    def _write_runner_csv(
        self, path: pathlib.Path, heap_values: dict[str, str], checksum: str = "7"
    ) -> None:
        row = {
            "implementation": "eidos-scalar",
            "category": self.KEY[0],
            "operation": self.KEY[1],
            "input_format": self.KEY[2],
            "output_format": self.KEY[3],
            "reference_kind": "opencv_primitive",
            "semantic_status": "exact_candidate",
            "semantic_note": "fixture",
            "sample": "0",
            "batch": "1",
            "elapsed_ns": "10",
            "ns_per_iter": "10.0",
            "mpix_per_s": "1.0",
            "input_width": "2",
            "input_height": "2",
            "output_width": "2",
            "output_height": "2",
            "checksum": checksum,
            **heap_values,
        }
        with path.open("w", newline="") as target:
            target.write("# heap_counter=fixture\n")
            writer = csv.DictWriter(target, fieldnames=matrix.HARNESS_FIELDS)
            writer.writeheader()
            writer.writerow(row)

    def test_timing_csv_must_not_carry_heap_values(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / "samples.csv"
            self._write_runner_csv(path, {field: "" for field in matrix.HEAP_FIELDS})
            rows = matrix.read_raw(path)
            self.assertEqual("", rows[0]["heap_allocs"])
            with self.assertRaisesRegex(SystemExit, "invalid heap_allocs in heap pass"):
                matrix.read_raw(path, heap=True)
            self._write_runner_csv(path, {field: "1" for field in matrix.HEAP_FIELDS})
            with self.assertRaisesRegex(SystemExit, "carries heap measurement"):
                matrix.read_raw(path)
            rows = matrix.read_raw(path, heap=True)
            self.assertEqual("1", rows[0]["heap_setup_bytes"])

    def test_heap_rows_must_match_timing_checksums(self) -> None:
        row = {
            "implementation": "eidos-scalar",
            "category": self.KEY[0],
            "operation": self.KEY[1],
            "input_format": self.KEY[2],
            "output_format": self.KEY[3],
            "checksum": "7",
            "heap_allocs": "3",
            "heap_alloc_bytes": "96",
            "heap_peak_extra_bytes": "64",
            "heap_retained_bytes": "-16",
            "heap_setup_bytes": "4096",
        }
        heap = matrix.heap_cells_by_key(
            [row], "eidos-scalar", {self.KEY: "7"}, context="fixture"
        )
        self.assertEqual(-16, heap[self.KEY]["heap_retained_bytes"])
        with self.assertRaisesRegex(SystemExit, "checksum differs"):
            matrix.heap_cells_by_key([row], "eidos-scalar", {self.KEY: "8"}, context="fixture")

    def _cell(self, category: str, eidos: tuple[int, int], opencv: tuple[int, int]) -> dict[str, object]:
        cell: dict[str, object] = {
            "category": category,
            "operation": f"op_{category}_{eidos}_{opencv}",
            "input_format": "R8",
            "output_format": "R8",
        }
        key = (category, str(cell["operation"]), "R8", "R8")
        values = {
            "eidos": {"heap_allocs": eidos[0], "heap_peak_extra_bytes": eidos[1]},
            "opencv": {"heap_allocs": opencv[0], "heap_peak_extra_bytes": opencv[1]},
        }
        heap = {
            prefix: {
                key: {
                    "heap_allocs": value["heap_allocs"],
                    "heap_alloc_bytes": value["heap_peak_extra_bytes"],
                    "heap_peak_extra_bytes": value["heap_peak_extra_bytes"],
                    "heap_retained_bytes": 0,
                    "heap_setup_bytes": 0,
                }
            }
            for prefix, value in values.items()
        }
        matrix.attach_heap_columns([cell], heap["eidos"], heap["opencv"])
        return cell

    def test_zero_peak_cells_are_counted_not_divided(self) -> None:
        cells = [
            self._cell("luma", (0, 0), (0, 0)),
            self._cell("luma", (0, 0), (2, 400)),
            self._cell("filter", (1, 100), (4, 400)),
            self._cell("filter", (2, 200), (1, 50)),
        ]
        self.assertEqual("n/a", cells[0]["heap_opencv_over_eidos_peak_extra"])
        self.assertEqual("eidos", cells[1]["heap_lower_peak_extra"])
        self.assertEqual("4.000000", cells[2]["heap_opencv_over_eidos_peak_extra"])
        rows = matrix.heap_aggregate(cells)
        overall = rows[0]
        self.assertEqual(("overall", 4), (overall["group_type"], overall["cells"]))
        self.assertEqual(2, overall["heap_eidos_fewer_allocs"])
        self.assertEqual(1, overall["heap_opencv_fewer_allocs"])
        self.assertEqual(1, overall["heap_equal_allocs"])
        self.assertEqual(1, overall["heap_zero_peak_both"])
        self.assertEqual(1, overall["heap_zero_peak_eidos_only"])
        self.assertEqual(0, overall["heap_zero_peak_opencv_only"])
        self.assertEqual(2, overall["heap_peak_ratio_cells"])
        self.assertEqual("1.000000", overall["heap_opencv_over_eidos_peak_geomean"])
        self.assertEqual(3, overall["heap_eidos_allocs_per_call_total"])
        self.assertEqual(7, overall["heap_opencv_allocs_per_call_total"])
        by_category = {row["category"]: row for row in rows[1:]}
        self.assertEqual("n/a", by_category["luma"]["heap_opencv_over_eidos_peak_geomean"])
        lines = matrix.heap_report_lines(rows, 3)
        self.assertTrue(lines[0].startswith("## Heap memory"))
        self.assertTrue(any(line.startswith("| overall | 4 |") for line in lines))

    def test_heap_flag_is_off_by_default(self) -> None:
        argv = [str(SCRIPT), "--fresh-opencv-intent", "method-correction"]
        with mock.patch.object(sys, "argv", argv):
            self.assertFalse(matrix.parse_args().heap)
        with mock.patch.object(sys, "argv", [*argv, "--heap"]):
            self.assertTrue(matrix.parse_args().heap)


if __name__ == "__main__":
    unittest.main()
