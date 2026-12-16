"""scripts/nice-run.sh names its scope eidos-<job>-<pid> (gate for scripts/gate.sh).

systemd-run is a stub on PATH that records its arguments: the test never talks to the
host's user or system manager.
"""

from __future__ import annotations

import os
import pathlib
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]

STUB = """#!/bin/sh
printf '%s\\n' "$@" > "$NICE_RUN_TEST_ARGS"
"""


class Unit(unittest.TestCase):
    def unit_of(self, *cmd):
        with tempfile.TemporaryDirectory() as d:
            d = pathlib.Path(d)
            (d / "env.sh").write_text("")
            stub = d / "bin" / "systemd-run"
            stub.parent.mkdir()
            stub.write_text(STUB)
            stub.chmod(0o755)
            out = d / "args"
            env = dict(os.environ, EIDOS_AREA=str(d), NICE_RUN_TEST_ARGS=str(out),
                       PATH=f"{stub.parent}:{os.environ['PATH']}")
            p = subprocess.run(["bash", str(ROOT / "scripts" / "nice-run.sh"), *cmd], env=env,
                               capture_output=True, text=True, check=True)
            args = out.read_text().splitlines()
        self.assertIn("--unit", args, (cmd, args, p.stderr))
        return args[args.index("--unit") + 1], args

    def test_the_gate_is_eidos_gate_pid(self):
        for cmd in (["scripts/gate.sh"],
                    ["/usr/bin/time", "-f", "GATE WALL %e s", "scripts/gate.sh", "--lanes", "all"]):
            unit, args = self.unit_of(*cmd)
            self.assertRegex(unit, r"^eidos-gate-[0-9]+$", cmd)
            self.assertEqual(args[-len(cmd):], cmd)  # the command itself is unchanged

    def test_other_jobs_are_eidos_job_pid(self):
        self.assertRegex(self.unit_of("cargo", "test", "-p", "eidos-mask")[0], r"^eidos-cargo-[0-9]+$")
        self.assertRegex(self.unit_of("/usr/bin/time", "cargo", "check")[0], r"^eidos-time-[0-9]+$")

    def test_a_name_only_of_unit_safe_characters(self):
        self.assertRegex(self.unit_of("./odd name.sh")[0], r"^eidos-odd_name_sh-[0-9]+$")


if __name__ == "__main__":
    unittest.main()
