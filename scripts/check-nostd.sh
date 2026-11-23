#!/usr/bin/env bash
# Builds and lints the Eidos crates without `std` for bare-metal targets,
# links the smoke crate's firmware image, and runs the no_std code paths on
# the host (docs/portability.md).
#
# Each crate in NOSTD_CRATES must build with `--no-default-features` alone:
# selecting only these packages keeps every std-only crate (and its `std`
# requests) out of the build. Add a crate here when it is ported.
#
# Usage: check-nostd.sh [SECTION...]. With no argument every section runs;
# the sections are independent, so they can also run at the same time (each
# with its own CARGO_TARGET_DIR, as the CI replica does):
#   thumbv7em-none-eabihf, aarch64-unknown-none   lints, stage-timing lints, firmware image
#   riscv32imc-unknown-none-elf                   lints with critical-section
#   host-scalar, host-x86-simd                    host tests without std, per feature set
#   smoke                                         the smoke op set, no_std and std
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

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

crates=(eidos-core eidos-scratch eidos-frame eidos-sampling eidos-filter eidos-calibration eidos-estimation eidos-reconstruction eidos-geometry eidos-mask eidos-motion eidos-color eidos-contour eidos-draw eidos eidos-nostd-smoke)
package_args=()
for crate in "${crates[@]}"; do
    package_args+=(-p "$crate")
done

all_sections=(thumbv7em-none-eabihf aarch64-unknown-none riscv32imc-unknown-none-elf host-scalar host-x86-simd smoke)
if [[ $# -eq 0 ]]; then
    sections=("${all_sections[@]}")
else
    sections=("$@")
    for section in "${sections[@]}"; do
        if [[ " ${all_sections[*]} " != *" $section "* ]]; then
            echo "unknown section $section (sections: ${all_sections[*]})" >&2
            exit 2
        fi
    done
fi
selected() {
    [[ " ${sections[*]} " == *" $1 "* ]]
}

# NOSTD_CHECK_ONLY=1 (scripts/gate.sh, for bare targets a change does not select):
# the bare-target sections compile only, `cargo check` with the clippy steps'
# targets and features; no lints, no firmware link.
lint() {
    if [[ -n "${NOSTD_CHECK_ONLY:-}" ]]; then
        cargo check "$@"
    else
        cargo clippy "$@" -- -D warnings
    fi
}

installed_targets="$(rustup target list --installed 2>/dev/null || true)"
have_target() {
    grep -qx "$1" <<<"$installed_targets"
}
# A selected section whose target is not installed checks nothing: that fails (zero items is
# a failure); NOSTD_SKIP_MISSING_TARGETS=1 skips it instead, for a local run only.
missing_target() {
    if [[ -n "${NOSTD_SKIP_MISSING_TARGETS:-}" ]]; then
        echo "==> SKIPPED $1: target not installed (rustup target add $1)"
        return 0
    fi
    echo "FAILED: $1 is not installed (rustup target add $1); the section would check nothing" >&2
    exit 1
}

for target in thumbv7em-none-eabihf aarch64-unknown-none; do
    selected "$target" || continue
    if ! have_target "$target"; then
        missing_target "$target"
        continue
    fi
    for features in "" simd "simd,neon,x86"; do
        echo "==> clippy $target [${features:-scalar}]"
        lint --locked --target "$target" --no-default-features \
            --features "$features" "${package_args[@]}"
    done
    if [[ -z "${NOSTD_CHECK_ONLY:-}" ]]; then
        echo "==> firmware image $target"
        cargo build --locked --release --target "$target" -p eidos-nostd-smoke \
            --features firmware,simd,neon,x86
    fi
    # The sub-step timers read the platform clock without std.
    echo "==> clippy $target [stage-timing]"
    lint --locked --target "$target" --no-default-features \
        --features eidos-mask/stage-timing,eidos-contour/stage-timing \
        -p eidos-core -p eidos-mask -p eidos-contour
done

# Targets without compare-and-swap: atomics, Arc and the spin locks through
# the platform's critical section.
if selected riscv32imc-unknown-none-elf && ! have_target riscv32imc-unknown-none-elf; then
    missing_target riscv32imc-unknown-none-elf
elif selected riscv32imc-unknown-none-elf; then
    echo "==> clippy riscv32imc-unknown-none-elf [critical-section]"
    lint --locked --target riscv32imc-unknown-none-elf --no-default-features \
        --features critical-section "${package_args[@]}"
fi

# The host runs the no_std paths (libm, spin locks, compile-time SIMD
# selection): the test harness links std, the crates do not. One test
# thread: without std, backend_tally's count is one global value (a no_std
# build has no threads), so parallel test threads would see each other's
# notes.
#
# eidos-test-fixtures (the op crates' dev-dependency) leaves `std` off
# unless the crate under test turns it on, so every op crate's tests run
# without std here. The guard proves it: nothing in these builds may ask
# for an Eidos crate's or Styx's `std`.
host_crates=(eidos-core eidos-scratch eidos-frame eidos-calibration eidos-estimation eidos-reconstruction eidos-sampling eidos-filter eidos-geometry eidos-mask eidos-motion eidos-color eidos-contour eidos-draw eidos)
host_args=()
for crate in "${host_crates[@]}"; do
    host_args+=(-p "$crate")
done
for features in "" "x86,simd"; do
    section=host-${features:-scalar}
    selected "${section//,/-}" || continue
    echo "==> host tests without std [${features:-scalar}]"
    if cargo tree --locked -e features --no-default-features --features "$features" "${host_args[@]}" \
        | grep -E '(eidos-[a-z-]+|styx-format|styx-frame|styx-simd) feature "std"'; then
        echo "a no_std host test build turns std on (above)" >&2
        exit 1
    fi
    # One test thread (backend_tally is a global without std): one slot of the gate's budget.
    scripts/pool-slots.sh 1 cargo test --locked --no-default-features --features "$features" "${host_args[@]}" \
        -- --test-threads=1
done
if selected smoke; then
    echo "==> smoke op set: no_std and std builds against the same digests"
    # These rebuild the op crates and run for well under a second: opt-level 0.
    CARGO_PROFILE_TEST_OPT_LEVEL=0 scripts/pool-slots.sh 1 cargo test --locked -p eidos-nostd-smoke
    CARGO_PROFILE_TEST_OPT_LEVEL=0 scripts/pool-slots.sh 1 cargo test --locked -p eidos-nostd-smoke --features x86,simd
    CARGO_PROFILE_TEST_OPT_LEVEL=0 scripts/pool-slots.sh 1 cargo test --locked -p eidos-nostd-smoke --features std
fi
echo "no_std checks passed (${sections[*]})"
