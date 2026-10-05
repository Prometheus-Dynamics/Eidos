#!/usr/bin/env bash
# Fails if a vector kernel calls an x86 intrinsic out of line.
#
# Intrinsics beyond the SSE2 baseline (SSSE3, SSE4, AVX, AVX2) only inline
# inside the `#[target_feature]` entry that `vector::dispatch` provides. Kernel
# code that wraps them in closures or array adaptors can leave them as real
# calls, which silently costs up to 20x on AVX2. This builds the release test
# binaries of every crate with vector kernels (and of eidos-frame, whose
# tests drive every primitive on every backend), keeping symbols, and lists any
# such intrinsic that survived as its own function.
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

crates=(eidos-frame eidos-color eidos-contour eidos-draw eidos-filter eidos-geometry eidos-mask eidos-motion eidos-sampling)
package_args=()
for crate in "${crates[@]}"; do
    package_args+=(-p "$crate")
done

mapfile -t binaries < <(
    CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target}/inlined-intrinsics" \
        CARGO_PROFILE_RELEASE_STRIP=none \
        cargo test --release --locked --lib --no-run --no-default-features --features std,x86 \
        "${package_args[@]}" --message-format=json 2>/dev/null |
        python3 -c '
import json, sys
for line in sys.stdin:
    try:
        message = json.loads(line)
    except ValueError:
        continue
    if message.get("executable"):
        print(message["executable"])
'
)
if [[ ${#binaries[@]} -ne ${#crates[@]} ]]; then
    echo "expected ${#crates[@]} test binaries, built ${#binaries[@]}" >&2
    exit 1
fi

pattern='core_arch::x86(_64)?::(ssse3|sse41|sse42|avx|avx2|fma)::'
status=0
for binary in "${binaries[@]}"; do
    outlined=$(nm -C "$binary" | grep -E "$pattern" || true)
    if [[ -n "$outlined" ]]; then
        echo "Out-of-line x86 intrinsics in $(basename "$binary"):" >&2
        echo "$outlined" | awk '{$1 = ""; $2 = ""; print}' | sort -u >&2
        status=1
    fi
done
if [[ $status -eq 0 ]]; then
    echo "All x86 intrinsics in ${#binaries[@]} crates inline into their dispatch entries."
fi
exit $status
