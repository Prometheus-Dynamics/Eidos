from __future__ import annotations

import csv
import importlib.util
import json
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import myra_matrix_multi as multi  # noqa: E402


def load(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


MATRIX_SCRIPT = ROOT / "scripts/bench-myra-opencv5-matrix.py"
matrix = load("bench_myra_opencv5_matrix_multi_test", MATRIX_SCRIPT)
bundle = load("benchmark_bundle", ROOT / "scripts/benchmark-bundle.py")


def sample_row(implementation: str, checksum: str, ns: str, width: str = "640") -> dict[str, str]:
    return {
        "implementation": implementation,
        "category": "luma",
        "operation": "box_blur_3x3",
        "input_format": "R8",
        "output_format": "R8",
        "reference_kind": "opencv_primitive",
        "semantic_status": "exact_candidate",
        "semantic_note": "checksum decides equivalence",
        "sample": "0",
        "batch": "1",
        "elapsed_ns": ns,
        "ns_per_iter": ns,
        "mpix_per_s": "1.0",
        "input_width": width,
        "input_height": "480",
        "output_width": width,
        "output_height": "480",
        "checksum": checksum,
    }


class OrchestratorOptionTests(unittest.TestCase):
    BASE = [str(MATRIX_SCRIPT), "--fresh-opencv-intent", "method-correction"]

    def parse(self, *extra: str):
        with mock.patch.object(sys, "argv", [*self.BASE, *extra]):
            return matrix.parse_args()

    def test_default_invocation_stays_single_size_scalar(self) -> None:
        args = self.parse()
        self.assertFalse(args.multi_pass)
        self.assertIsNone(args.sizes)
        self.assertEqual((), args.eidos_features)
        self.assertEqual("eidos-scalar", args.eidos_implementation)

    def test_sizes_and_parallel_select_multi_pass(self) -> None:
        args = self.parse("--sizes", "canonical,640x480")
        self.assertTrue(args.multi_pass)
        args = self.parse("--parallel-threads", "4")
        self.assertTrue(args.multi_pass)
        self.assertEqual("canonical", args.sizes)

    def test_multi_pass_rejects_reuse_and_route_sidecar(self) -> None:
        with self.assertRaises(SystemExit), mock.patch("sys.stderr"):
            self.parse("--sizes", "640x480", "--route-sidecar")
        with self.assertRaises(SystemExit), mock.patch("sys.stderr"):
            self.parse("--parallel-cpu-affinity", "0-3")

    def test_eidos_features_are_canonical_and_exclude_rayon(self) -> None:
        self.assertEqual(("x86", "simd"), matrix.parse_eidos_features("simd, x86"))
        self.assertEqual("eidos-x86+simd", matrix.eidos_implementation_label(("x86", "simd")))
        self.assertEqual("eidos-neon+rayon", matrix.eidos_implementation_label(("neon", "rayon")))
        self.assertEqual("no_default_features+x86", matrix.eidos_profile_label(("x86",)))
        with self.assertRaises(ValueError):
            matrix.parse_eidos_features("avx512")
        with self.assertRaises(SystemExit), mock.patch("sys.stderr"):
            self.parse("--eidos-features", "rayon")


class SummaryTests(unittest.TestCase):
    def test_cells_carry_input_dimensions_and_other_implementations(self) -> None:
        eidos = [sample_row("eidos-neon", "7", "100")]
        opencv = [sample_row("opencv-5.0.0", "7", "200")]
        cells = matrix.summarize_cells(eidos, opencv, 1, "eidos-neon")
        self.assertEqual(("640", "480"), (cells[0]["input_width"], cells[0]["input_height"]))
        self.assertEqual("eidos", cells[0]["performance_winner"])

    def test_mismatched_input_dimensions_are_rejected(self) -> None:
        eidos = [sample_row("eidos-scalar", "7", "100")]
        opencv = [sample_row("opencv-5.0.0", "7", "200", width="320")]
        with self.assertRaisesRegex(SystemExit, "input dimensions differ"):
            matrix.summarize_cells(eidos, opencv, 1)


class MultiPassHelperTests(unittest.TestCase):
    def test_size_tokens(self) -> None:
        self.assertEqual(["canonical", "640x480"], multi.parse_size_tokens("canonical, 640x480"))
        for invalid in ("", "640", "642x480", "640x480,640x480", "0x480"):
            with self.assertRaises(ValueError, msg=invalid):
                multi.parse_size_tokens(invalid)

    def test_without_categories_drops_only_the_category_filter(self) -> None:
        filters = ["--operations", "a,b", "--categories", "luma", "--formats", "R8"]
        self.assertEqual(
            ["--operations", "a,b", "--formats", "R8"], multi.without_categories(filters)
        )

    def test_failure_reason_names_oom_kills_and_last_error_line(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            log = pathlib.Path(directory) / "run.log"
            log.write_text("benchmarking x\nError: input is 1x1, expected 2x2\n")
            self.assertEqual("", multi.failure_reason(0, log))
            self.assertIn("SIGKILL", multi.failure_reason(-9, log))
            self.assertEqual(
                "exit 1: Error: input is 1x1, expected 2x2", multi.failure_reason(1, log)
            )

    def test_size_manifest_round_trip(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            (root / "640x480.ppm").write_bytes(b"P6")
            (root / "640x480.pgm").write_bytes(b"P5")
            (root / "sizes.csv").write_text(
                "label,width,height,canonical,rgb,luma\n"
                "640x480,640,480,false,640x480.ppm,640x480.pgm\n"
            )
            sizes = multi.read_size_manifest(root)
            self.assertEqual("640x480", sizes[0].label)
            self.assertFalse(sizes[0].canonical)
            (root / "640x480.pgm").unlink()
            with self.assertRaisesRegex(SystemExit, "missing"):
                multi.read_size_manifest(root)

    def test_parallel_thread_count_follows_affinity(self) -> None:
        self.assertEqual(4, multi.resolve_parallel_threads(0, "8-11"))
        self.assertEqual(3, multi.resolve_parallel_threads(0, "0,2,5"))
        self.assertEqual(6, multi.resolve_parallel_threads(6, "8-11"))


class BundleTests(unittest.TestCase):
    LEDGER = [
        {"crate": "filter", "operation": "blur_box", "input_format": "R8", "output_format": "R8",
         "path": "native", "axis": axis, "status": status, "reason": ""}
        for axis, status in (("portable-simd", "covered"), ("x86", "covered"),
                             ("neon", "missing"), ("rayon", "inapplicable"))
    ]

    def test_coverage_lookup_by_cell_then_operation(self) -> None:
        coverage = bundle.Coverage(self.LEDGER)
        cell = coverage.lookup(("filter", "blur_box"), "R8", "R8")
        self.assertEqual("cell", cell["coverage_match"])
        self.assertEqual("native", cell["eidos_path"])
        self.assertEqual("missing", cell["coverage_neon"])
        self.assertEqual("inapplicable", cell["coverage_rayon"])
        other = coverage.lookup(("filter", "blur_box"), "RG24", "R8")
        self.assertEqual(("operation", ""), (other["coverage_match"], other["eidos_path"]))
        none = coverage.lookup(("filter", "nope"), "R8", "R8")
        self.assertEqual("not_in_ledger", none["coverage_x86"])

    def write_run(self, root: pathlib.Path) -> None:
        (root / "inputs").mkdir(parents=True)
        (root / "inputs/operation_variants.csv").write_text(
            "category,benchmark_operation,public_crate,public_operation,support_crate,support_operation\n"
            "luma,box_blur_3x3,filter,blur_box,filter,blur_box\n"
        )
        (root / "platform.json").write_text(json.dumps({
            "platform": "x86_64-host",
            "sizes": [{"label": "640x480", "width": 640, "height": 480, "canonical": False}],
            "eidos_implementations": {"single": "eidos-scalar"},
        }))
        cell = {
            "platform": "x86_64-host", "thread_mode": "single", "threads": "1",
            "size_label": "640x480", "canonical_size": "false",
            "eidos_implementation": "eidos-scalar", "category": "luma",
            "operation": "box_blur_3x3", "input_format": "R8", "output_format": "R8",
            "reference_kind": "opencv_primitive", "semantic_status": "exact_candidate",
            "equivalence_status": "exact_checksum", "output_checksum_match": "true",
            "eidos_median_ns": "307200.0", "opencv_median_ns": "614400.0",
            "opencv_over_eidos_speedup": "2.0", "performance_winner": "eidos",
            "input_width": "640", "input_height": "480", "eidos_backend": "scalar",
            "heap_status": "measured", "eidos_heap_allocs": "0",
        }
        with (root / "cell_summary.csv").open("w", newline="") as target:
            writer = csv.DictWriter(target, fieldnames=list(cell))
            writer.writeheader()
            writer.writerow(cell)
        with (root / "skipped_cells.csv").open("w", newline="") as target:
            writer = csv.DictWriter(target, fieldnames=multi.SKIPPED_FIELDS)
            writer.writeheader()
            writer.writerow({
                "platform": "x86_64-host", "thread_mode": "single", "threads": "1",
                "size_label": "640x480", "canonical_size": "false", "category": "luma",
                "operation": "box_blur_3x3", "input_format": "RG24", "output_format": "R8",
                "side": "eidos", "pass_kind": "timing", "reason": "eidos: killed by signal 9",
            })

    def test_bundle_rows_measured_and_skipped(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            run = root / "run"
            self.write_run(run)
            ledger = root / "ledger.csv"
            with ledger.open("w", newline="") as target:
                writer = csv.DictWriter(target, fieldnames=list(self.LEDGER[0]))
                writer.writeheader()
                writer.writerows(self.LEDGER)
            out = root / "bundle"
            argv = ["benchmark-bundle.py", "--run", str(run), "--coverage", str(ledger),
                    "--output-dir", str(out)]
            with mock.patch.object(sys, "argv", argv), mock.patch("builtins.print"):
                self.assertEqual(0, bundle.main())
            data = json.loads((out / "bench-bundle.json").read_text())
            self.assertEqual(1, data["schema_version"])
            rows = {row["input_format"]: row for row in data["rows"]}
            measured = rows["R8"]
            self.assertEqual("measured", measured["status"])
            self.assertEqual("1.000000", measured["eidos_ns_per_pixel"])
            self.assertEqual("covered", measured["coverage_x86"])
            self.assertEqual("native", measured["eidos_path"])
            skipped = rows["RG24"]
            self.assertEqual("skipped", skipped["status"])
            self.assertIn("killed by signal 9", skipped["skip_reason"])
            self.assertEqual(640 * 480, skipped["input_pixels"])
            header = (out / "bench-rows.csv").read_text().splitlines()[0].split(",")
            self.assertEqual(bundle.ROW_FIELDS, header)
            self.assertEqual("all_api_work", data["summaries"][0]["scope"])


if __name__ == "__main__":
    unittest.main()
