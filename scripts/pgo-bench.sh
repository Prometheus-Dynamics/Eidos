#!/usr/bin/env bash
# Profile-guided build of the tag detector bench (`tag_compare_bench`):
# instrumented build, training runs, profile merge, PGO build.
#
#   scripts/pgo-bench.sh --target TRIPLE --train LIST --out DIR
#       [--features F] [--cpu CPU]... [--rustflags FLAGS] [--base]
#
# - TRIPLE: x86_64-unknown-linux-gnu, aarch64-unknown-linux-musl or
#   riscv64gc-unknown-linux-musl (any target whose std ships
#   profiler_builtins). A foreign target's training runs go through
#   qemu-<arch>-static.
# - LIST: one training run per line, `RAW WIDTH HEIGHT MODE [FRAMES]`
#   (headerless 8-bit grey, MODE full|search|tracked as tag_compare_bench
#   takes it; `#` starts a comment). Keep the frames you evaluate on out of
#   it.
# - --features: the bench's features, `graph` always included (default
#   `graph`; `graph,neon,simd` for the aarch64 NEON build, `graph,rvv` for
#   RVV).
# - --cpu: a qemu CPU model the training runs under; repeat it to run every
#   line once per model (default cortex-a76 on aarch64,
#   rv64,v=true,vlen=128 on riscv64). The NEON code picks its in-order
#   variants from the CPU it runs on, so a profile meant for A53/A55 and A76
#   alike trains with `--cpu cortex-a76 --cpu cortex-a55`: code no training
#   run reaches is optimised as cold.
# - --rustflags: extra flags for both builds (for example
#   `-Ctarget-cpu=cortex-a76`). The profile only fits a build with the same
#   flags, features and sources.
# - --base: also build the same configuration without the profile, as
#   DIR/tag_compare_bench.base, for an A/B.
#
# Writes DIR/eidos.profdata (the merged profile, the file a consumer passes
# to `-Cprofile-use`) and DIR/tag_compare_bench (the PGO build). The
# llvm-profdata used is the one shipped with the active toolchain
# (`rustup component add llvm-tools`), because the raw profile format
# follows rustc's LLVM, not the system's. CARGO_TARGET_DIR defaults to
# DIR/target. docs/pgo.md has the measured gains and the consumer recipe.
set -euo pipefail

target="" train="" out="" features="graph" extra="" base=0
cpus=()
while [ $# -gt 0 ]; do
    case "$1" in
        --target) target=$2; shift 2 ;;
        --train) train=$2; shift 2 ;;
        --out) out=$2; shift 2 ;;
        --features) features=$2; shift 2 ;;
        --cpu) cpus+=("$2"); shift 2 ;;
        --rustflags) extra=$2; shift 2 ;;
        --base) base=1; shift ;;
        -h | --help) sed -n '2,/^set -e/p' "$0" | sed '$d; s/^# \{0,1\}//'; exit 0 ;;
        *) echo "pgo-bench: unknown argument $1" >&2; exit 2 ;;
    esac
done
[ -n "$target" ] && [ -n "$train" ] && [ -n "$out" ] || { echo "pgo-bench: --target, --train and --out are required" >&2; exit 2; }
case ",$features," in *,graph,*) ;; *) features="graph,$features" ;; esac

root=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
train=$(cd "$(dirname "$train")" && pwd)/$(basename "$train")
tdir=${CARGO_TARGET_DIR:-$out/target}
cd "$root" # rust-toolchain.toml
host=$(rustc -vV | sed -n 's/^host: //p')
sysroot=$(rustc --print sysroot)
profdata=$sysroot/lib/rustlib/$host/bin/llvm-profdata
[ -x "$profdata" ] || { echo "pgo-bench: $profdata missing: rustup component add llvm-tools" >&2; exit 1; }
rustc_llvm=$(rustc -vV | sed -n 's/^LLVM version: //p')
"$profdata" --version | grep -q "version ${rustc_llvm%%.*}\." || { echo "pgo-bench: $profdata is not LLVM $rustc_llvm" >&2; exit 1; }

runner=()
case "$target" in
    "$host") cpus=(native) ;;
    aarch64-*) runner=(qemu-aarch64-static); [ ${#cpus[@]} -gt 0 ] || cpus=(cortex-a76) ;;
    riscv64*) runner=(qemu-riscv64-static); [ ${#cpus[@]} -gt 0 ] || cpus=(rv64,v=true,vlen=128) ;;
    *) echo "pgo-bench: no runner for $target" >&2; exit 1 ;;
esac
case "$target" in
    *-linux-musl*) var=CARGO_TARGET_$(echo "$target" | tr 'a-z-' 'A-Z_')_LINKER; export "$var=${!var:-rust-lld}" ;;
esac

build() { # build SUBDIR RUSTFLAGS -> path of the binary
    RUSTFLAGS="$2" CARGO_TARGET_DIR="$tdir/$1" cargo build --release --locked -q \
        --manifest-path "$root/Cargo.toml" --target "$target" \
        -p eidos-benches --bin tag_compare_bench --features "$features" >&2 || return 1
    echo "$tdir/$1/$target/release/tag_compare_bench"
}

echo "pgo-bench: instrumented build ($target, features $features)" >&2
raw_dir=$out/profraw
rm -rf "$raw_dir"
mkdir -p "$raw_dir"
gen=$(build pgo-gen "$extra -Cprofile-generate=$raw_dir") || exit 1

n=0
while read -r raw w h mode frames; do
    case "$raw" in "" | \#*) continue ;; esac
    for cpu in "${cpus[@]}"; do
        cpu_args=()
        [ ${#runner[@]} -gt 0 ] && cpu_args=(-cpu "$cpu")
        n=$((n + 1))
        echo "pgo-bench: train $n: $(basename "$raw") $mode ${frames:-all} frames ($cpu)" >&2
        LLVM_PROFILE_FILE="$raw_dir/train-%m-%p.profraw" "${runner[@]}" "${cpu_args[@]}" "$gen" \
            --raw "$raw" --width "$w" --height "$h" --mode "$mode" --frames "${frames:-0}" \
            --warmup 0 --jsonl /dev/null --ms-csv /dev/null < /dev/null > /dev/null
    done
done < "$train"
[ "$n" -gt 0 ] || { echo "pgo-bench: $train has no training runs" >&2; exit 1; }

"$profdata" merge -o "$out/eidos.profdata" "$raw_dir"/*.profraw
echo "pgo-bench: merged $(ls "$raw_dir" | wc -l) raw profiles into $out/eidos.profdata" >&2

echo "pgo-bench: PGO build" >&2
use=$(build pgo-use "$extra -Cprofile-use=$out/eidos.profdata") || exit 1
cp "$use" "$out/tag_compare_bench"
if [ "$base" = 1 ]; then
    echo "pgo-bench: base build" >&2
    base_bin=$(build pgo-base "$extra") || exit 1
    cp "$base_bin" "$out/tag_compare_bench.base"
fi
echo "pgo-bench: wrote $out/tag_compare_bench" >&2
