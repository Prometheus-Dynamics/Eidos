#!/usr/bin/env bash
# The acceleration lanes: runs the crates' tests once per backend with the
# conformance evidence on (daedalus_accel::conform appends JSON lines to
# ACCEL_RESULTS_DIR), dumps the Eidos registry (eidos-accel-registry), and
# renders docs/backend-matrix.{md,csv} with Daedalus's `accel-matrix`.
#
#   scripts/ci-accel.sh OUT_DIR [LANE...]
#
# Lanes (default: all):
#   scalar        host x86_64, the crate's std (and aruco, a functional
#                 feature of eidos-draw) features only (the portable
#                 build: every kernel route falls back to scalar), with
#                 ACCEL_SCALAR_LANE set so each conform test records its ops
#                 on the scalar backend
#   x86           host x86_64, the crate's std/simd/x86 features
#   aarch64       the aarch64 test board (tools/ci/aarch64-native.sh), or
#                 qemu-aarch64 without one, std,neon,simd
#   armv7         qemu-arm -cpu cortex-a7, std,neon, built with +neon:
#                 daedalus-accel's conform counts ARMv7 NEON (and RVV) only
#                 when the target feature is in the rustflags (stable `cfg`
#                 cannot see it there), and Eidos's kernels detect NEON at run
#                 time (EIDOS_ARMV7_NEON=1)
#   a53 a55       qemu-aarch64 -cpu cortex-a53 / cortex-a55, the in-order
#                 core class (eidos_frame::arm_core::CoreClass, read from
#                 the emulated MIDR): every crate's tests as in the aarch64
#                 lane, with ACCEL_CORE_CLASS set so each NEON64 record is
#                 the `inorder` variant's (on both cores): the
#                 neon64[inorder] column, for the in-order variants and the
#                 default kernels the class shares (`inorder_shared`)
#   rvv128 rvv256 rvv512
#                 qemu-riscv64 -cpu rv64,v=true,vlen=N, std,rvv, built with +v
#                 (crates with an `rvv` feature)
#   gpu           eidos-daedalus backend conformance with `gpu` on lavapipe
#                 (Mesa's CPU Vulkan driver; the default adapter if it is missing)
#   render        the registry dump and docs/backend-matrix.{md,csv}
#
# CRATES (env) narrows the crates of the CPU lanes (default: every crate with
# a `neon` feature or a `daedalus-accel` dev-dependency). ACCEL_MATRIX (env)
# is the accel-matrix binary; without it the render lane installs it from the
# pinned Daedalus rev into OUT_DIR. A lane
# whose toolchain (target, qemu, linker) is missing is skipped with a note;
# its cells stay untested. Each lane's test log is OUT_DIR/<lane>.log and its
# evidence OUT_DIR/results/<lane>/.
set -uo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

out="${1:?usage: ci-accel.sh OUT_DIR [LANE...]}"
shift
mkdir -p "$out"
out="$(cd "$out" && pwd)"
lanes=("$@")
if [[ ${#lanes[@]} -eq 0 ]]; then
    lanes=(scalar x86 aarch64 armv7 a53 a55 rvv128 rvv256 rvv512 gpu render)
fi
accel_rev="$(sed -n 's/^daedalus-accel = .*rev = "\([0-9a-f]*\)".*/\1/p' Cargo.toml)"

if [[ -n "${CRATES:-}" ]]; then
    read -r -a crates <<<"$CRATES"
else
    crates=()
    for toml in crates/*/Cargo.toml; do
        name="$(basename "$(dirname "$toml")")"
        case "$name" in benches | nostd-smoke | daedalus | daedalus-plugin | eidos | accel-registry) continue ;; esac
        # Crates with a backend feature, and crates whose tests record
        # conformance evidence (a scalar-only crate such as eidos-calibration).
        if grep -q '^neon *=' "$toml" || grep -q '^daedalus-accel' "$toml"; then
            crates+=("eidos-$name")
        fi
    done
fi

# The kernels as shipped: opt-level 3 with no overflow checks or debug
# assertions (a dev build does not vectorise, and the asm check counts packed
# instructions only), without debug info.
export CARGO_PROFILE_TEST_OPT_LEVEL="${CARGO_PROFILE_TEST_OPT_LEVEL:-3}"
export CARGO_PROFILE_TEST_OVERFLOW_CHECKS="${CARGO_PROFILE_TEST_OVERFLOW_CHECKS:-false}"
export CARGO_PROFILE_TEST_DEBUG_ASSERTIONS="${CARGO_PROFILE_TEST_DEBUG_ASSERTIONS:-false}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-false}"
export CARGO_PROFILE_DEV_OPT_LEVEL="${CARGO_PROFILE_DEV_OPT_LEVEL:-3}"
export CARGO_PROFILE_DEV_OVERFLOW_CHECKS="${CARGO_PROFILE_DEV_OVERFLOW_CHECKS:-false}"
export CARGO_PROFILE_DEV_DEBUG_ASSERTIONS="${CARGO_PROFILE_DEV_DEBUG_ASSERTIONS:-false}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-false}"
export ACCEL_REV="${ACCEL_REV:-$(git rev-parse --short HEAD 2>/dev/null)}"

has() { grep -q "^$2 *=" "crates/${1#eidos-}/Cargo.toml"; }
features_of() {
    local c="$1" f=()
    shift
    for feature in "$@"; do has "$c" "$feature" && f+=("$feature"); done
    local IFS=,
    echo "${f[*]}"
}
target_installed() { rustup target list --installed 2>/dev/null | grep -qx "$1"; }

fail=0
# run LANE CRATE CARGO_SUBCOMMAND ARGS...: one crate's tests, evidence into the lane's dir.
run() {
    local lane="$1" crate="$2"
    shift 2
    echo "### $lane $crate: cargo $*" | tee -a "$out/$lane.log"
    local start status
    start=$(wc -l <"$out/$lane.log")
    if [[ -n "${RUN_TOOL:-}" ]]; then
        # RUN_TOOL stands in for `cargo test` (the aarch64 lane's board runner);
        # it copies the evidence the tests write back into the lane's dir.
        ACCEL_RESULTS_DIR="$out/results/$lane" EIDOS_NATIVE_COLLECT="$out/results/$lane" \
            "$RUN_TOOL" -p "$crate" "${@:2}" >>"$out/$lane.log" 2>&1
    else
        ACCEL_RESULTS_DIR="$out/results/$lane" cargo "$1" -p "$crate" "${@:2}" >>"$out/$lane.log" 2>&1
    fi
    status=$?
    tail -n +"$((start + 1))" "$out/$lane.log" | grep -E '^test result|FAILED' || true
    if [[ $status -ne 0 ]]; then
        echo "LANE-FAILED $lane $crate" | tee -a "$out/$lane.log"
        fail=$((fail + 1))
    fi
}

lane_scalar() {
    export ACCEL_TARGET=x86_64-unknown-linux-gnu ACCEL_RUNNER=native
    for c in "${crates[@]}"; do
        ACCEL_SCALAR_LANE=1 run scalar "$c" test --no-default-features --features "$(features_of "$c" std aruco)"
    done
}

lane_x86() {
    export ACCEL_TARGET=x86_64-unknown-linux-gnu ACCEL_RUNNER=native
    for c in "${crates[@]}"; do
        run x86 "$c" test --no-default-features --features "$(features_of "$c" std simd x86)"
    done
}

lane_aarch64() {
    local t=aarch64-unknown-linux-musl
    if ! target_installed $t || ! command -v qemu-aarch64-static >/dev/null; then
        echo "LANE-SKIPPED aarch64: $t or qemu-aarch64-static missing" | tee -a "$out/aarch64.log"
        return
    fi
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER=qemu-aarch64-static
    export ACCEL_TARGET=$t ACCEL_RUNNER=qemu-aarch64
    # On the aarch64 test board when tools/ci/aarch64-native.sh has one
    # configured (EIDOS_NATIVE_CONFIG), else under qemu; EIDOS_AARCH64_RUNNER=qemu
    # forces qemu. On the board the evidence's runner reads "board".
    for c in "${crates[@]}"; do
        RUN_TOOL="$root_dir/tools/ci/aarch64-native.sh" \
            run aarch64 "$c" test --no-default-features --features "$(features_of "$c" std neon simd)"
        asm_check aarch64 "$c" $t --no-default-features --features "$(features_of "$c" std neon simd)"
    done
}

# The accel-matrix binary at `$accel_rev` (ACCEL_MATRIX overrides it).
accel_matrix() {
    local matrix="${ACCEL_MATRIX:-$out/accel/bin/accel-matrix}"
    [[ -x "$matrix" ]] || cargo install -q --git https://github.com/Prometheus-Dynamics/Daedalus.git \
        --rev "$accel_rev" daedalus-accel --features generator --root "$out/accel" >>"$out/render.log" 2>&1
    echo "$matrix"
}

# asm_check LANE CRATE TARGET CARGO_ARGS...: for the crate's kernels the
# compiler vectorizes (a `symbol` in the registry, e.g. `neon_compiler` in
# docs/accel/eidos-ops.toml), records whether the symbol's code in the
# lane's test binaries has the backend's vector instructions.
asm_check() {
    local lane="$1" crate="$2" target="$3"
    shift 3
    local registry="$out/registry.json" subset="$out/registry-$crate.json"
    if [[ ! -f "$registry" ]]; then
        ACCEL_TARGET= ACCEL_REGISTRY_OUT="$registry" cargo test -q -p eidos-accel-registry >>"$out/$lane.log" 2>&1 \
            || { echo "LANE-FAILED $lane $crate: registry dump" | tee -a "$out/$lane.log"; fail=$((fail + 1)); return; }
    fi
    # Only this crate's kernels (their tests live in it).
    python3 -c 'import json, sys
d = json.load(open(sys.argv[1]))
prefix = sys.argv[3].replace("-", "_") + "::"
d["kernels"] = [k for k in d["kernels"] if k.get("symbol") and k["test"].startswith(prefix)]
json.dump(d, open(sys.argv[2], "w"))
print(len(d["kernels"]))' "$registry" "$subset" "$crate" >"$out/asm-count" || return
    [[ "$(cat "$out/asm-count")" == 0 ]] && return
    local matrix bins
    matrix="$(accel_matrix)"
    bins=$(cargo test -p "$crate" --target "$target" "$@" --no-run --message-format=json 2>>"$out/$lane.log" \
        | python3 -c 'import json, sys
for line in sys.stdin:
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get("executable") and m.get("target", {}).get("kind") == ["lib"]:
        print(m["executable"])')
    for bin in $bins; do
        echo "### $lane $crate: asm check of $bin" | tee -a "$out/$lane.log"
        "$matrix" asm --registry "$subset" --binary "$bin" --target "$target" --out "$out/results/$lane" \
            --objdump "${ACCEL_OBJDUMP:-llvm-objdump}" >>"$out/$lane.log" 2>&1 \
            || { echo "LANE-FAILED $lane $crate: asm check" | tee -a "$out/$lane.log"; fail=$((fail + 1)); }
    done
}

# The in-order core class: the cores' own MIDR picks the class, so every
# NEON kernel the tests run here is the class's kernel and its record is the
# `inorder` variant's (ACCEL_CORE_CLASS; the A55 lane's core also has dot
# products, which a variant that uses them records itself).
lane_in_order() {
    local cpu="$1" lane="$2" class="$3" t=aarch64-unknown-linux-musl
    if ! target_installed $t || ! command -v qemu-aarch64-static >/dev/null; then
        echo "LANE-SKIPPED $lane: $t or qemu-aarch64-static missing" | tee -a "$out/$lane.log"
        return
    fi
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER="qemu-aarch64-static -cpu $cpu"
    export ACCEL_TARGET=$t ACCEL_RUNNER="qemu-aarch64 cpu=$cpu" ACCEL_CORE_CLASS=$class
    for c in "${crates[@]}"; do
        run "$lane" "$c" test --target $t --no-default-features --features "$(features_of "$c" std neon simd)"
    done
    unset ACCEL_CORE_CLASS
}

lane_a53() { lane_in_order cortex-a53 a53 inorder; }
lane_a55() { lane_in_order cortex-a55 a55 inorder+dotprod; }

lane_armv7() {
    local t=armv7-unknown-linux-musleabihf
    if ! target_installed $t || ! command -v qemu-arm-static >/dev/null; then
        echo "LANE-SKIPPED armv7: $t or qemu-arm-static missing" | tee -a "$out/armv7.log"
        return
    fi
    export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_RUSTFLAGS="-C linker=rust-lld -C linker-flavor=ld.lld -C target-feature=+neon"
    export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_RUNNER="$root_dir/scripts/qemu-arm.sh"
    export ACCEL_TARGET=$t ACCEL_RUNNER="qemu-arm cortex-a7"
    for c in "${crates[@]}"; do
        ARM_QEMU_CPU=cortex-a7 EIDOS_ARMV7_NEON=1 ARM_EXPECT_NEON=1 \
            run armv7 "$c" test --target $t --no-default-features --features "$(features_of "$c" std neon)"
    done
}

lane_rvv() {
    local vlen="$1" lane="rvv$1" t=riscv64gc-unknown-linux-musl
    if ! target_installed $t || ! command -v qemu-riscv64-static >/dev/null; then
        echo "LANE-SKIPPED $lane: $t or qemu-riscv64-static missing" | tee -a "$out/$lane.log"
        return
    fi
    # rust-lld cannot link the musl startup objects for riscv64; zig cc can.
    local linker="${RISCV64_MUSL_LINKER:-}"
    if [[ -z "$linker" ]]; then
        if ! command -v zig >/dev/null; then
            echo "LANE-SKIPPED $lane: no riscv64 musl linker (set RISCV64_MUSL_LINKER or install zig)" | tee -a "$out/$lane.log"
            return
        fi
        linker="$out/riscv64-musl-cc"
        printf '#!/bin/sh\nexec zig cc -target riscv64-linux-musl "$@"\n' >"$linker"
        chmod +x "$linker"
    fi
    export CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_MUSL_LINKER="$linker"
    export CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C target-feature=+v"
    export CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_MUSL_RUNNER="$root_dir/scripts/qemu-riscv64.sh"
    export ACCEL_TARGET=$t ACCEL_RUNNER="qemu-riscv64 vlen=$vlen"
    for c in "${crates[@]}"; do
        has "$c" rvv || continue
        RVV_QEMU_CPU="rv64,v=true,vlen=$vlen" RVV_EXPECT_V=1 \
            run "$lane" "$c" test --target $t --no-default-features --features "$(features_of "$c" std rvv)"
    done
}

lane_gpu() {
    local icd
    icd="$(ls /usr/share/vulkan/icd.d/lvp_icd.*x86_64*.json 2>/dev/null | head -1)"
    if [[ -n "$icd" ]]; then
        export VK_ICD_FILENAMES="$icd" VK_DRIVER_FILES="$icd"
    else
        echo "note: lavapipe ICD not found; the conformance test uses the default adapter" | tee -a "$out/gpu.log"
    fi
    export ACCEL_TARGET=x86_64-unknown-linux-gnu ACCEL_RUNNER=native
    run gpu eidos-daedalus test --features gpu --test backend_conformance -- --nocapture
    # Devices opened from many threads at once (the Vulkan loader unloads
    # drivers while enumerating): lavapipe, then radeon when present.
    run gpu eidos-daedalus test --features gpu --test gpu_concurrent_open -- --nocapture
    # The frame import: keyframe references halved on the GPU from dmabuf
    # frames, each equal to the CPU's half (skips without a dma-heap).
    run gpu eidos-benches test --features gpu --test gpu_frame_import -- --nocapture
    local radeon
    radeon="$(ls /usr/share/vulkan/icd.d/radeon_icd.*x86_64*.json 2>/dev/null | head -1)"
    if [[ -n "$radeon" ]]; then
        VK_ICD_FILENAMES="$radeon" VK_DRIVER_FILES="$radeon" \
            run gpu eidos-daedalus test --features gpu --test gpu_concurrent_open -- --nocapture
        VK_ICD_FILENAMES="$radeon" VK_DRIVER_FILES="$radeon" \
            run gpu eidos-benches test --features gpu --test gpu_frame_import -- --nocapture
    fi
    # The conformance test passes without an adapter (it skips the GPU
    # variants, and records nothing for them).
    grep -q '^conformance gpu adapter' "$out/gpu.log" || echo "LANE-SKIPPED gpu: no Vulkan adapter" | tee -a "$out/gpu.log"
}

lane_render() {
    ACCEL_REGISTRY_OUT="$out/registry.json" cargo test -q -p eidos-accel-registry >>"$out/render.log" 2>&1 \
        || { echo "LANE-FAILED render: registry dump" | tee -a "$out/render.log"; fail=$((fail + 1)); return; }
    local matrix
    matrix="$(accel_matrix)"
    local args=(render --registry "$out/registry.json" --scan . --out docs/)
    mkdir -p "$out/results"
    args+=(--results "$out/results") # every lane's evidence (read recursively)
    [[ -f docs/backend-matrix.csv ]] && args+=(--baseline docs/backend-matrix.csv)
    "$matrix" "${args[@]}" 2>&1 | tee -a "$out/render.log"
    [[ ${PIPESTATUS[0]} -eq 0 ]] || { echo "LANE-FAILED render" | tee -a "$out/render.log"; fail=$((fail + 1)); }
}

for lane in "${lanes[@]}"; do
    case "$lane" in
        scalar | x86 | aarch64 | armv7 | a53 | a55 | gpu | render) : >"$out/$lane.log"; "lane_$lane" ;;
        rvv128 | rvv256 | rvv512) : >"$out/$lane.log"; lane_rvv "${lane#rvv}" ;;
        *) echo "unknown lane $lane" >&2; exit 2 ;;
    esac
done
echo "ACCEL_DONE fail=$fail"
exit $((fail > 0))
