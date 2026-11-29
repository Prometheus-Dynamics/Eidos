"""The shipped binaries hold no path of the build machine (scripts/check-shipped-paths.sh).

A real cdylib built by rustc from a source file under a planted machine prefix holds
that path in its panic locations: the scan goes red on it and names it, and passes
the same library built with the prefix remapped. The gate runs the check as its own
step, on a full run and when the check's inputs change, and a red step turns the gate
red.

Run: python3 -m unittest scripts/tests/test_shipped_paths.py (scripts/ci.sh checks).
"""

from __future__ import annotations

import importlib.util
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "check-shipped-paths.sh"

spec = importlib.util.spec_from_file_location("gate_shipped", ROOT / "scripts" / "gate.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)

LIB = """#[unsafe(no_mangle)]
pub extern "C" fn eidos_planted(x: u32) -> u32 {
    if x == 7 {
        panic!("planted");
    }
    x + 1
}
"""


class Scan(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="shipped-paths."))
        # The planted build machine: its home, holding the sources it builds from.
        self.home = self.tmp / "machine-home"
        self.src = self.home / "work" / "planted" / "src" / "lib.rs"
        self.src.parent.mkdir(parents=True)
        self.src.write_text(LIB)
        self.env = dict(os.environ, HOME=str(self.home), TMPDIR=str(self.tmp / "t"))
        for k in ("EIDOS_AREA", "CARGO_HOME", "EIDOS_CARGO_HOME", "EIDOS_SHIPPED_PATHS_EXTRA"):
            self.env.pop(k, None)

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def build(self, *flags):
        out = self.tmp / f"lib{len(list(self.tmp.glob('*.so')))}.so"
        subprocess.run(["rustc", "--edition", "2024", "--crate-type", "cdylib", "-O", "-C", "strip=symbols",
                        *flags, "-o", str(out), str(self.src)], check=True, capture_output=True)
        return out

    def scan(self, *files, env=None):
        return subprocess.run([str(SCRIPT), "scan", *map(str, files)], capture_output=True, text=True,
                              env=env or self.env)

    def test_a_shipped_library_holding_a_machine_path_is_red_and_named(self):
        lib = self.build()
        self.assertIn(str(self.src).encode(), lib.read_bytes(), "the plant: rustc kept the source path")
        r = self.scan(lib)
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn(f"FAILED: {lib} holds", r.stdout)
        self.assertIn(f"under {self.home}", r.stdout)
        self.assertIn(str(self.src.parent), r.stdout, "the hit is shown")
        self.assertNotIn("SHIPPED_PATHS_DONE", r.stdout)

    def test_the_same_library_with_the_prefix_remapped_passes(self):
        lib = self.build(f"--remap-path-prefix={self.home}=/neutral")
        self.assertNotIn(str(self.home).encode(), lib.read_bytes())
        r = self.scan(lib)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("SHIPPED_PATHS_DONE hits=0 files=1", r.stdout)

    def test_every_machine_prefix_is_looked_for(self):
        for name in ("EIDOS_AREA", "CARGO_HOME", "EIDOS_CARGO_HOME", "EIDOS_SHIPPED_PATHS_EXTRA"):
            prefix = self.tmp / f"planted-{name.lower()}"
            f = self.tmp / f"{name}.bin"
            f.write_bytes(b"\x7fELF\x00" + f"{prefix}/vendor/dep-1.0.0/src/lib.rs".encode() + b"\x00")
            r = self.scan(f, env=dict(self.env, **{name: str(prefix)}))
            self.assertEqual(r.returncode, 1, (name, r.stdout))
            self.assertIn(f"under {prefix}", r.stdout)
        tmp = self.tmp / "t"
        f = self.tmp / "tmpdir.bin"
        f.write_bytes(f"{tmp}/build/out.o".encode())
        self.assertEqual(self.scan(f).returncode, 1)

    def test_a_missing_file_is_red(self):
        r = self.scan(self.tmp / "absent.so")
        self.assertEqual(r.returncode, 1)
        self.assertIn("no such file", r.stdout)


class Gate(unittest.TestCase):
    def test_the_step_runs_on_a_full_run_and_when_its_inputs_change(self):
        self.assertEqual(gate.shipped_paths_reason(["crates/aruco/src/lib.rs"], True), "full run")
        self.assertEqual(gate.shipped_paths_reason(["scripts/check-shipped-paths.sh"], False),
                         "scripts/check-shipped-paths.sh")
        self.assertEqual(gate.shipped_paths_reason(["scripts/cargo-home.sh", "docs/gate.md"], False),
                         "scripts/cargo-home.sh")

    def test_not_in_every_gate(self):
        self.assertIsNone(gate.shipped_paths_reason(["crates/aruco/src/lib.rs", "CHANGELOG.md"], False))

    def test_a_red_step_turns_the_gate_red(self):
        sel = ["host:checks", "host:main"]
        ok = {"host:checks": "passed", "host:main": "passed"}
        self.assertTrue(gate.verdict(dict(ok, **{"step:shipped-paths": "passed"}), sel))
        self.assertFalse(gate.verdict(dict(ok, **{"step:shipped-paths": "failed"}), sel))
        self.assertTrue(gate.verdict(dict(ok, **{"step:op-icount": "not-run(no-baseline-op)"}), sel))

    def test_the_step_passes_only_with_its_end_marker(self):
        self.assertEqual(gate.end_marker(["scripts/check-shipped-paths.sh"]), r"^SHIPPED_PATHS_DONE hits=0 ")


if __name__ == "__main__":
    unittest.main()
