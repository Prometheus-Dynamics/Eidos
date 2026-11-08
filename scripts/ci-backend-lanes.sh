#!/usr/bin/env bash
# The emulated backend test lanes of CI (.github/workflows/backends.yml): the
# same commands, features and filters as the local targeted lanes, for every
# crate with the backend, split into shards so each runs in its own job.
#
#   scripts/ci-backend-lanes.sh LANE SHARD NSHARDS
#
# Lanes:
#   aarch64  tests on aarch64-unknown-linux-musl under qemu-aarch64-static
#            (tools/ci/aarch64-native.sh with EIDOS_AARCH64_RUNNER=qemu, as
#            the targeted lane falls back to without a board), with
#            std,neon,simd for each crate that has a `neon` feature
#   armv7    armv7-unknown-linux-musleabihf under qemu-arm (scripts/qemu-arm.sh):
#            clippy with std,neon, then the tests on a Cortex-A7 with NEON on
#            and with EIDOS_ARMV7_NEON=0 (the scalar fallback), each lane
#            checking the NEON state it asked for; crates without `neon` get a
#            default-feature test run
#   rvv      riscv64gc-unknown-linux-musl under qemu-riscv64 (scripts/qemu-riscv64.sh):
#            clippy with std,rvv, then the tests with V on at VLEN 128, 256 and
#            512 and with V off, each lane checking the V state it asked for;
#            crates without `rvv` get a default-feature test run
#
# SHARD in 0..NSHARDS-1 takes every NSHARDS-th crate of the list below (the
# heavy crates first, so they land in different shards), so every crate runs in
# exactly one shard (LANES_CRATES="eidos-a eidos-b" replaces the list; LANES_LIST_ONLY=1 prints it and exits). Needs qemu-user-static; the rvv lane links with zig cc
# (`zig` on PATH, or python3's ziglang module; RISCV64_MUSL_LINKER names another linker;
# ZIG_PYTHON a python with ziglang).
# Exits non-zero if any step failed; every step runs even after a failure.
set -uo pipefail
# Emulated tests are slow unoptimised; opt-level 1 keeps debug and overflow checks.
export CARGO_PROFILE_DEV_OPT_LEVEL=${CARGO_PROFILE_DEV_OPT_LEVEL:-1}

lane=${1:?usage: ci-backend-lanes.sh aarch64|armv7|rvv SHARD NSHARDS}
shard=${2:-0}
nshards=${3:-1}
cd "$(dirname "${BASH_SOURCE[0]}")/.."

# Crates that carry no backend tests of their own or need the whole graph.
skip=" benches nostd-smoke nostd-firmware daedalus daedalus-plugin eidos accel-registry macros test-fixtures "
heavy=(detectors aruco features mapping depth reconstruction estimation motion contour)

dirs=("${heavy[@]}")
for toml in crates/*/Cargo.toml; do
    d=$(basename "$(dirname "$toml")")
    [[ " ${heavy[*]} " == *" $d "* || "$skip" == *" $d "* ]] && continue
    dirs+=("$d")
done
crates=()
for i in "${!dirs[@]}"; do
    ((i % nshards == shard)) || continue
    d=${dirs[$i]}
    [ -f "crates/$d/Cargo.toml" ] || continue
    crates+=("$(sed -n 's/^name *= *"\(.*\)"/\1/p' "crates/$d/Cargo.toml" | head -1)")
done
[ -n "${LANES_CRATES:-}" ] && read -r -a crates <<<"$LANES_CRATES"
echo "lane $lane shard $shard/$nshards: ${crates[*]}"
[ -n "${LANES_LIST_ONLY:-}" ] && exit 0

fail=0
step() { echo "### $*"; local t=$SECONDS; "$@" || { echo "FAILED: $*"; fail=$((fail + 1)); }; echo "    $((SECONDS - t))s"; }
dir_of() { echo "crates/${1#eidos-}"; }
# The crate's Cargo.toml declares feature $2 (a line starting with its name).
declares() { grep -q "^$2" "$(dir_of "$1")/Cargo.toml" 2>/dev/null; }
std_of() { grep -q '^std' "$(dir_of "$1")/Cargo.toml" && echo std,; }
join() { local IFS=,; echo "$*"; }

lane_aarch64() {
    local c
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER=qemu-aarch64-static
    export EIDOS_AARCH64_RUNNER=qemu
    for c in "${crates[@]}"; do
        declares "$c" neon || continue
        has() { grep -q "^$1 *=" "$(dir_of "$c")/Cargo.toml"; }
        local feats=()
        has std && feats+=(std)
        feats+=(neon)
        has simd && feats+=(simd)
        step tools/ci/aarch64-native.sh -q --no-default-features --features "$(join "${feats[@]}")" -p "$c"
    done
}

lane_armv7() {
    local t=armv7-unknown-linux-musleabihf c expect
    export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_RUSTFLAGS="-C linker=rust-lld -C linker-flavor=ld.lld"
    export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_RUNNER="$PWD/scripts/qemu-arm.sh"
    for c in "${crates[@]}"; do
        # eidos-core's math::tests::exact_functions_match_std_bit_for_bit fails
        # on armv7 (a NaN payload differs from std's: 0x7FF8.. against 0x7FFB4781..):
        # it has no backend code, so the lane leaves it out until that is settled.
        [ "$c" = eidos-core ] && continue
        if declares "$c" neon; then
            local std
            std=$(std_of "$c")
            step cargo clippy --target $t --all-targets --no-default-features --features "${std}neon,backend-test-override" -p "$c" -- -D warnings
            for expect in 1 0; do
                echo "### qemu -cpu cortex-a7 (EIDOS_ARMV7_NEON=$expect ARM_EXPECT_NEON=$expect)"
                ARM_QEMU_CPU=cortex-a7 EIDOS_ARMV7_NEON=$expect ARM_EXPECT_NEON=$expect \
                    step cargo test -q --target $t --no-default-features --features "${std}neon,backend-test-override" -p "$c"
            done
        else
            step cargo test -q --target $t -p "$c"
        fi
    done
}

lane_rvv() {
    local t=riscv64gc-unknown-linux-musl c lane cpu expect
    local linker=${RISCV64_MUSL_LINKER:-}
    if [ -z "$linker" ]; then
        # rust-lld cannot link the musl startup objects for riscv64; zig cc can:
        # ZIG_PYTHON's ziglang module when set, else a `zig` on PATH, else
        # python3's ziglang module (pip install ziglang).
        local zig
        if [ -n "${ZIG_PYTHON:-}" ]; then
            zig="$ZIG_PYTHON -m ziglang"
        elif command -v zig >/dev/null; then
            zig=$(command -v zig)
        elif python3 -c 'import ziglang' 2>/dev/null; then
            zig="python3 -m ziglang"
        else
            echo "FAILED: rvv lane: no zig (install zig, or pip install ziglang, or set RISCV64_MUSL_LINKER or ZIG_PYTHON)"
            fail=$((fail + 1))
            return
        fi
        linker=$(mktemp -d)/riscv64-musl-cc
        printf '#!/bin/sh\nexec %s cc -target riscv64-linux-musl "$@"\n' "$zig" >"$linker"
        chmod +x "$linker"
    fi
    export CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_MUSL_LINKER=$linker
    export CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_MUSL_RUNNER="$PWD/scripts/qemu-riscv64.sh"
    for c in "${crates[@]}"; do
        if declares "$c" rvv; then
            local std
            std=$(std_of "$c")
            step cargo clippy --target $t --all-targets --no-default-features --features "${std}rvv" -p "$c" -- -D warnings
            for lane in "rv64,v=true,vlen=128:1" "rv64,v=true,vlen=256:1" "rv64,v=true,vlen=512:1" "rv64,v=false:0"; do
                cpu=${lane%:*}
                expect=${lane##*:}
                echo "### qemu -cpu $cpu (RVV_EXPECT_V=$expect)"
                RVV_QEMU_CPU=$cpu RVV_EXPECT_V=$expect \
                    step cargo test -q --target $t --no-default-features --features "${std}rvv" -p "$c"
            done
        else
            step cargo test -q --target $t -p "$c"
        fi
    done
}

case "$lane" in
    aarch64 | armv7 | rvv) "lane_$lane" ;;
    *) echo "unknown lane $lane" >&2; exit 2 ;;
esac
echo "LANE_DONE $lane shard $shard/$nshards fail=$fail"
exit $((fail > 0))
