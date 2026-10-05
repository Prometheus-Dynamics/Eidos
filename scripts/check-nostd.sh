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
# Only crates whose dev-dependencies leave `std` off belong in the first
# runs: a crate that tests through eidos-test-fixtures (std-only;
# eidos-filter, -motion, -color, -geometry, -mask, -contour, -draw) turns
# `std` back on for every crate it reaches in the same cargo run.
# eidos-mask, eidos-contour and eidos-draw run on their own: their own code
# takes its no_std paths there, over std builds of core and frame. Every
# op crate's no_std paths also run through the smoke op set below.
echo "==> host tests without std"
cargo test --locked --no-default-features -p eidos-core -p eidos-scratch -p eidos-frame -p eidos-calibration \
    -- --test-threads=1
cargo test --locked --no-default-features --features x86,simd -p eidos-frame -p eidos-scratch \
    -- --test-threads=1
cargo test --locked --no-default-features -p eidos-mask -p eidos-contour -p eidos-draw \
    -- --test-threads=1
cargo test --locked --no-default-features --features x86,simd -p eidos-mask -p eidos-contour -p eidos-draw \
    -- --test-threads=1
echo "==> smoke op set: no_std and std builds against the same digests"
cargo test --locked -p eidos-nostd-smoke
cargo test --locked -p eidos-nostd-smoke --features x86,simd
cargo test --locked -p eidos-nostd-smoke --features std
echo "no_std checks passed"
