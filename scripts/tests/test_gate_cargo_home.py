"""The gate's own cargo home: a home per run side by side, one source path, keys that ignore it.

scripts/cargo-home.sh in a throwaway repository (a lock file, a stand-in `cargo`),
the real scripts/ci-backend-lanes.sh with a stand-in `cargo` that records the
CARGO_HOME of every run, and scripts/gate_keys.py on a stand-in build.

Run: python3 -m unittest scripts/tests/test_gate_cargo_home.py (scripts/ci.sh checks).
"""

from __future__ import annotations

import importlib.util
import json
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "cargo-home.sh"

# A stand-in cargo for the lane: builds "succeed" with one test binary; each run (tests
# or doctests) appends the CARGO_HOME it resolved in to FAKE_HOMES.
FAKE_CARGO = r"""#!/bin/sh
case "$1 $2" in
    "nextest --version") echo "cargo-nextest 0.0.0-stand-in"; exit 0 ;;
    "nextest run") echo "${CARGO_HOME:-unset}" >>"$FAKE_HOMES"; sleep 0.3; exit 0 ;;
esac
case "$1" in
    test)
        for a in "$@"; do
            if [ "$a" = --no-run ]; then
                echo '{"reason":"compiler-artifact","executable":"/bin/true","target":{"kind":["lib"]}}'
                echo '{"reason":"build-finished","success":true}'
                exit 0
            fi
        done
        echo "${CARGO_HOME:-unset}" >>"$FAKE_HOMES"; sleep 0.3; exit 0 ;;
esac
exit 0
"""


# A stand-in cargo for scripts/cargo-home.sh: `fetch` puts crate files into CARGO_HOME
# (FAKE_NEW_CRATE adds one); `vendor DIR` writes them into DIR, counts its calls in
# CARGO_HOME/.vendor-calls and prints the source replacement.
FETCH_CARGO = r"""#!/bin/sh
case "$1" in
fetch)
    mkdir -p "$CARGO_HOME/registry/cache/index.test"
    echo crate >"$CARGO_HOME/registry/cache/index.test/dep-1.0.0.crate"
    [ -z "${FAKE_NEW_CRATE:-}" ] || echo crate >"$CARGO_HOME/registry/cache/index.test/$FAKE_NEW_CRATE.crate" ;;
vendor)
    for a in "$@"; do dir=$a; done
    mkdir -p "$dir" && ls "$CARGO_HOME/registry/cache/index.test" >"$dir/packages"
    echo call >>"$CARGO_HOME/.vendor-calls"
    printf '[source.crates-io]\nreplace-with = "vendored-sources"\n\n[source.vendored-sources]\ndirectory = "%s"\n' "$dir" ;;
esac
"""


class Homes(unittest.TestCase):
    """Every home reads the dependencies' sources at one path, and holds no copy of them."""

    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="gate-cargo-home."))
        self.repo = self.tmp / "repo"
        self.repo.mkdir()
        (self.repo / "Cargo.lock").write_text('[[package]]\nname = "dep"\n')
        for args in (["init", "-q"], ["add", "-A"],
                     ["-c", "user.email=g@t", "-c", "user.name=g", "commit", "-q", "-m", "lock"]):
            subprocess.run(["git", "-C", str(self.repo), *args], check=True, capture_output=True)
        self.home = self.tmp / "home"
        self.home.mkdir()
        (self.home / "config.toml").write_text("[net]\noffline = true\n")
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir()
        (bin_dir / "cargo").write_text(FETCH_CARGO)
        (bin_dir / "cargo").chmod(0o755)
        self.env = dict(os.environ, PATH=f"{bin_dir}:{os.environ['PATH']}")
        self.env.pop("FAKE_NEW_CRATE", None)

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def script(self, *args, env=None, check=True):
        return subprocess.run([str(SCRIPT), *args], cwd=self.repo, capture_output=True, text=True,
                              env=env or self.env, check=check)

    def vendor_calls(self):
        return len((self.home / ".vendor-calls").read_text().split())

    def test_build_and_run_homes_read_the_one_vendor_path(self):
        self.script("fetch", str(self.home))
        runs = pathlib.Path(self.script("runs", str(self.home), "2").stdout.strip())
        build = (self.home / "build" / "config.toml").read_text()
        self.assertIn("offline = true", build)
        self.assertIn(f'directory = "{self.home}/vendor"', build)
        self.assertNotIn("vendor.new", build)
        self.assertEqual(sorted(p.name for p in runs.iterdir()), ["s1", "s2"])
        for s in ("s1", "s2"):
            self.assertEqual(sorted(p.name for p in (runs / s).iterdir()), ["config.toml"], "no sources in a run home")
            self.assertEqual((runs / s / "config.toml").read_text(), build)

    def test_every_home_remaps_the_cargo_home_out_of_what_rustc_writes(self):
        # A panic location in a vendored crate would otherwise ship this machine's path
        # (scripts/check-shipped-paths.sh); the gate and every build read the same flags.
        self.script("fetch", str(self.home))
        runs = pathlib.Path(self.script("runs", str(self.home), "1").stdout.strip())
        flags = [f'"--remap-path-prefix={p}=cargo-home"'
                 for p in dict.fromkeys([str(self.home), str(self.home.resolve())])]
        # The toolchain's rust-src, which rustc points std's paths at when it is installed,
        # maps back to the /rustc/<hash> paths std ships with.
        rustc = lambda *a: subprocess.run(["rustc", *a], cwd=self.repo, capture_output=True,
                                          text=True, check=True).stdout
        sysroot = rustc("--print", "sysroot").strip()
        commit = next(l.split(": ", 1)[1] for l in rustc("-vV").splitlines() if l.startswith("commit-hash: "))
        flags.append(f'"--remap-path-prefix={sysroot}/lib/rustlib/src/rust=/rustc/{commit}"')
        expected = "rustflags = [" + ", ".join(flags) + "]"
        for config in (self.home / "build" / "config.toml", runs / "s1" / "config.toml"):
            text = config.read_text()
            self.assertIn("[build]\n" + expected + "\n", text, config)

    def test_a_home_reached_through_a_link_remaps_both_paths(self):
        link = self.tmp / "link"
        link.symlink_to(self.home)
        self.script("fetch", str(link))
        build = (self.home / "build" / "config.toml").read_text()
        self.assertIn(f'"--remap-path-prefix={link}=cargo-home", '
                      f'"--remap-path-prefix={self.home.resolve()}=cargo-home"', build)

    def test_sources_are_vendored_again_only_when_the_fetch_changes(self):
        self.script("fetch", str(self.home))
        self.script("fetch", str(self.home))
        self.assertEqual(self.vendor_calls(), 1, "the same fetch keeps the vendored files (and their times)")
        self.script("fetch", str(self.home), env=dict(self.env, FAKE_NEW_CRATE="dep-1.1.0"))
        self.assertEqual(self.vendor_calls(), 2)
        self.assertIn("dep-1.1.0.crate", (self.home / "vendor" / "packages").read_text())
        self.assertFalse((self.home / "vendor.new").exists())

    def test_runs_of_an_unfetched_home_are_refused(self):
        r = self.script("runs", str(self.home), "2", check=False)
        self.assertEqual(r.returncode, 2)
        self.assertIn("not fetched", r.stderr)

    def test_a_home_without_its_config_is_refused(self):
        (self.home / "config.toml").unlink()
        r = self.script("fetch", str(self.home), check=False)
        self.assertEqual(r.returncode, 2)
        self.assertIn("no config.toml", r.stderr)


class LaneHomes(unittest.TestCase):
    """scripts/ci-backend-lanes.sh armv7 on one crate, both NEON variants, runs side by side."""

    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="gate-lane-homes."))
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir()
        (bin_dir / "cargo").write_text(FAKE_CARGO)
        (bin_dir / "cargo").chmod(0o755)
        self.runs = self.tmp / "runs"
        self.env = dict(os.environ, PATH=f"{bin_dir}:{os.environ['PATH']}", LANES_CRATES="eidos-mask",
                        LANES_VARIANTS="neon1 neon0", LANES_RUNNER="nextest", LANES_REUSE="0", LANES_RUNS="3",
                        FAKE_HOMES=str(self.tmp / "homes"), EIDOS_GATE_RECORDS=str(self.tmp / "rec"),
                        CARGO_TARGET_DIR=str(self.tmp / "target"), TMPDIR=str(self.tmp),
                        CARGO_HOME=str(self.tmp / "home"), EIDOS_CARGO_RUN_HOMES=str(self.runs))
        for k in ("EIDOS_QEMU_TOKENS", "LANES_CHECK_ONLY"):
            self.env.pop(k, None)

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def lane(self):
        (self.tmp / "homes").write_text("")
        return subprocess.run(["bash", "scripts/ci-backend-lanes.sh", "armv7", "0", "1"], cwd=ROOT, env=self.env,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120)

    def test_each_run_resolves_in_a_copy_of_its_own(self):
        for s in ("s1", "s2", "s3"):
            (self.runs / s).mkdir(parents=True)
        p = self.lane()
        self.assertEqual(p.returncode, 0, p.stdout[-2000:])
        homes = (self.tmp / "homes").read_text().split()
        self.assertEqual(len(homes), 4, homes)  # tests and doctests, two variants
        self.assertTrue(set(homes) <= {str(self.runs / s) for s in ("s1", "s2", "s3")}, homes)
        self.assertGreater(len(set(homes)), 1, "runs side by side never share a copy")

    def test_a_missing_copy_fails_the_lane_by_name(self):
        p = self.lane()
        self.assertNotEqual(p.returncode, 0)
        self.assertIn(f"no cargo home {self.runs}/s1", p.stdout)


class Keys(unittest.TestCase):
    """Which copy of the cargo home a run uses never changes its key."""

    def test_the_cargo_home_is_not_a_key_input(self):
        spec = importlib.util.spec_from_file_location("gate_keys", ROOT / "scripts" / "gate_keys.py")
        keys = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(keys)
        with tempfile.TemporaryDirectory() as d:
            build = pathlib.Path(d) / "build.json"
            build.write_text(json.dumps({"reason": "compiler-artifact", "executable": "/bin/true",
                                         "target": {"kind": ["lib"]}}) + "\n")
            names = ("CARGO_HOME", "EIDOS_CARGO_HOME", "EIDOS_CARGO_RUN_HOMES")
            saved = {n: os.environ.get(n) for n in names}
            got = []
            try:
                for home in ("a", "b"):
                    for n in names:
                        os.environ[n] = os.path.join(d, home)
                        os.makedirs(os.environ[n], exist_ok=True)
                    self.assertFalse(set(names) & set(keys.env_names()))
                    r = subprocess.run(["python3", str(ROOT / "scripts" / "gate_keys.py"), "key", "--build-json",
                                        str(build), "--crate-dir", str(ROOT / "crates" / "mask")],
                                       capture_output=True, text=True)
                    self.assertEqual(r.returncode, 0, r.stderr)
                    got.append(r.stdout.strip())
            finally:
                for n, v in saved.items():
                    if v is None:
                        os.environ.pop(n, None)
                    else:
                        os.environ[n] = v
            self.assertEqual(got[0], got[1])


if __name__ == "__main__":
    unittest.main()
