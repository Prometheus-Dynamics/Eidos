#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

# `scripts/ci.sh checks` runs only the text checks (formatting, file sizes,
# names, the acceleration inventory) and the push check's unit test: what a
# change to documentation alone needs (scripts/gate.sh, gate.py verify-push). With no argument everything runs.
case "${1:-all}" in
    all | checks) only=${1:-all} ;;
    *) echo "usage: scripts/ci.sh [checks]" >&2; exit 2 ;;
esac

# Tests build the workspace crates at opt-level 1, as CI does (Cargo.toml keeps
# 0 for local edit-build loops); opt-level 0 runs the image tests 5-15x slower.
export CARGO_PROFILE_TEST_OPT_LEVEL="${CARGO_PROFILE_TEST_OPT_LEVEL:-1}"
# No debug info in test and dev builds, as CI: no backtraces are printed there
# (panics still name file and line), and the line tables cost about a tenth
# of a test build and most of its target dir.
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-false}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-false}"
# No thin local LTO in test builds, as CI (the test binaries link faster, and
# their runs were not slower).
export CARGO_PROFILE_TEST_LTO="${CARGO_PROFILE_TEST_LTO:-off}"

echo "==> Checking formatting"
cargo fmt --check

echo "==> Checking file sizes"
"$root_dir/scripts/check-file-sizes.sh"

echo "==> Checking for downstream names"
"$root_dir/scripts/check-standalone-names.sh"

echo "==> Checking the acceleration inventory (every SIMD/GPU kernel file has a row)"
python3 "$root_dir/scripts/accel_inventory.py" check

echo "==> Checking that the mapper gate's null and control patches apply (benches/mapper-gate/nulls, controls)"
"$root_dir/scripts/check-mapgate-patches.sh"

echo "==> Checking that allocation-counting tests run one at a time (common::alloc::exclusive)"
"$root_dir/scripts/check-alloc-exclusive.sh"

echo "==> Checking for one revision of each org git crate in Cargo.lock (Daedalus, Styx, Lemnos)"
"$root_dir/scripts/check-one-dep-revision.sh"

echo "==> Checking that no code reads the gate's own settings (EIDOS_GATE_*, EIDOS_LANES_*)"
"$root_dir/scripts/check-gate-env.sh"

echo "==> Testing the gate: verify-push (docs and notes cost no gate run), and no false pass"
python3 -m unittest -q "$root_dir/scripts/tests/test_gate_verify_push.py" "$root_dir/scripts/tests/test_gate_false_pass.py" "$root_dir/scripts/tests/test_gate_checkout.py" "$root_dir/scripts/tests/test_gate_cargo_home.py" "$root_dir/scripts/tests/test_gate_rekey.py" "$root_dir/scripts/tests/test_gate_partial.py" "$root_dir/scripts/tests/test_shipped_paths.py" "$root_dir/scripts/tests/test_nice_run.py" "$root_dir/scripts/tests/test_dylib_load.py" "$root_dir/scripts/tests/test_same_detections.py"

if [ "$only" = checks ]; then
    echo "CI_DONE checks"
    exit 0
fi

echo "==> Running clippy"
cargo clippy --workspace --all-targets --all-features -- -D warnings

aarch64_target=aarch64-unknown-linux-musl
if rustup target list --installed 2>/dev/null | grep -qx "$aarch64_target"; then
    echo "==> Running clippy on the AArch64 vector backends"
    cargo clippy --target "$aarch64_target" --all-targets \
        --no-default-features --features neon,simd,rayon \
        -p eidos -p eidos-frame -p eidos-filter -p eidos-mask -p eidos-color -p eidos-geometry -p eidos-motion -p eidos-sampling -p eidos-draw -p eidos-contour -p eidos-aruco -p eidos-detectors -- -D warnings
    cargo clippy --target "$aarch64_target" --all-targets \
        --no-default-features --features std,neon -p eidos-scratch -- -D warnings
else
    echo "==> Skipping AArch64 clippy ($aarch64_target not installed)"
fi

echo "==> Checking that vector kernels inline their x86 intrinsics"
./scripts/check-inlined-intrinsics.sh

echo "==> Running tests"
# Under scripts/gate.sh the host test steps hold job slots of the gate's one budget
# (scripts/pool-slots.sh: N slots, N test threads); run alone they are unchanged.
"$root_dir/scripts/pool-slots.sh" "${EIDOS_HOST_TEST_SLOTS:-4}" cargo test --workspace

echo "==> Running the detector tests with the x86 SIMD kernels"
# The workspace run above builds the portable kernels only. The detector's tests
# (corner_truth: corner error against truth on blurred, pale and steep tags; the
# tracked-path tests) run again on the host's x86 SIMD build, which a speed change
# to an x86 kernel moves.
"$root_dir/scripts/pool-slots.sh" "${EIDOS_HOST_TEST_SLOTS:-4}" \
    cargo test -p eidos-detectors --features x86,simd

echo "==> Running the acceleration inventory's generator tests"
# daedalus-accel's tests cover its matrix generator, built only with `generator`
# (host tooling); the default-feature workspace run above builds none of them.
"$root_dir/scripts/pool-slots.sh" "${EIDOS_HOST_TEST_SLOTS:-4}" \
    cargo test -p daedalus-accel --features generator

echo "==> Running the row-parallel tests with Rayon"
"$root_dir/scripts/pool-slots.sh" "${EIDOS_RAYON_TEST_SLOTS:-4}" \
    cargo test -p eidos-filter -p eidos-mask -p eidos-motion -p eidos-draw --features rayon
echo "CI_DONE all"
