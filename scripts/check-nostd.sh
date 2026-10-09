#!/usr/bin/env bash
# Builds and lints the Eidos crates without `std` for bare-metal targets,
# links the smoke crate's firmware image, and runs the no_std code paths on
# the host (docs/portability.md).
#
# Each crate in NOSTD_CRATES must build with `--no-default-features` alone:
# selecting only these packages keeps every std-only crate (and its `std`
# requests) out of the build. Add a crate here when it is ported.
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

# Tests build the workspace crates at opt-level 1, as CI does (Cargo.toml keeps
# 0 for local edit-build loops); opt-level 0 runs the image tests 5-15x slower.
export CARGO_PROFILE_TEST_OPT_LEVEL="${CARGO_PROFILE_TEST_OPT_LEVEL:-1}"

crates=(eidos-core eidos-scratch eidos-frame eidos-sampling eidos-filter eidos-calibration eidos-geometry eidos-mask eidos-motion eidos-color eidos-contour eidos-draw eidos eidos-nostd-smoke)
package_args=()
for crate in "${crates[@]}"; do
    package_args+=(-p "$crate")
done

installed_targets="$(rustup target list --installed 2>/dev/null || true)"
have_target() {
    grep -qx "$1" <<<"$installed_targets"
}

for target in thumbv7em-none-eabihf aarch64-unknown-none; do
    if ! have_target "$target"; then
        echo "==> Skipping $target (rustup target add $target)"
        continue
    fi
    for features in "" simd "simd,neon,x86"; do
        echo "==> clippy $target [${features:-scalar}]"
        cargo clippy --locked --target "$target" --no-default-features \
            --features "$features" "${package_args[@]}" -- -D warnings
    done
    echo "==> firmware image $target"
    cargo build --locked --release --target "$target" -p eidos-nostd-smoke \
        --features firmware,simd,neon,x86
    # The sub-step timers read the platform clock without std.
    echo "==> clippy $target [stage-timing]"
    cargo clippy --locked --target "$target" --no-default-features \
        --features eidos-mask/stage-timing,eidos-contour/stage-timing \
        -p eidos-core -p eidos-mask -p eidos-contour -- -D warnings
done

# Targets without compare-and-swap: atomics, Arc and the spin locks through
# the platform's critical section.
if have_target riscv32imc-unknown-none-elf; then
    echo "==> clippy riscv32imc-unknown-none-elf [critical-section]"
    cargo clippy --locked --target riscv32imc-unknown-none-elf --no-default-features \
        --features critical-section "${package_args[@]}" -- -D warnings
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
host_crates=(eidos-core eidos-scratch eidos-frame eidos-calibration eidos-sampling eidos-filter eidos-geometry eidos-mask eidos-motion eidos-color eidos-contour eidos-draw eidos)
host_args=()
for crate in "${host_crates[@]}"; do
    host_args+=(-p "$crate")
done
for features in "" "x86,simd"; do
    echo "==> host tests without std [${features:-scalar}]"
    if cargo tree --locked -e features --no-default-features --features "$features" "${host_args[@]}" \
        | grep -E '(eidos-[a-z-]+|styx-core-rs) feature "std"'; then
        echo "a no_std host test build turns std on (above)" >&2
        exit 1
    fi
    cargo test --locked --no-default-features --features "$features" "${host_args[@]}" \
        -- --test-threads=1
done
echo "==> smoke op set: no_std and std builds against the same digests"
# These rebuild the op crates and run for well under a second: opt-level 0.
CARGO_PROFILE_TEST_OPT_LEVEL=0 cargo test --locked -p eidos-nostd-smoke
CARGO_PROFILE_TEST_OPT_LEVEL=0 cargo test --locked -p eidos-nostd-smoke --features x86,simd
CARGO_PROFILE_TEST_OPT_LEVEL=0 cargo test --locked -p eidos-nostd-smoke --features std
echo "no_std checks passed"
