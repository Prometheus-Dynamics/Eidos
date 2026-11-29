#!/usr/bin/env bash
# The shipped binaries hold no path of the machine that built them.
#
#   check-shipped-paths.sh            # builds every cdylib/staticlib of the workspace in
#                                     # release (what ships) and scans it
#   check-shipped-paths.sh scan F...  # scans files only
#
# A scan looks for the build machine's own prefixes, byte for byte: the repository
# root, HOME, EIDOS_AREA, CARGO_HOME (and the gate's cargo home, EIDOS_CARGO_HOME),
# TMPDIR or /tmp, and EIDOS_SHIPPED_PATHS_EXTRA (space-separated). Each hit is named
# with its count; the last line, `SHIPPED_PATHS_DONE hits=0 files=N`, comes only
# when there are none. The toolchain's own /rustc/<hash> paths are neutral already.
# The gate runs it as step:shipped-paths on a full run and when this script or
# scripts/cargo-home.sh changes (docs/gate.md).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd -P)

scan() {
    local prefixes=() p f n hits=0
    for p in "$root" "${HOME:-}" "${EIDOS_AREA:-}" "${CARGO_HOME:-}" "${EIDOS_CARGO_HOME:-}" \
        "${TMPDIR:-/tmp}" ${EIDOS_SHIPPED_PATHS_EXTRA:-}; do
        [ -n "$p" ] && [ "$p" != / ] || continue
        prefixes+=("${p%/}")
        [ -e "$p" ] && prefixes+=("$(cd "$p" 2>/dev/null && pwd -P || echo "${p%/}")")
    done
    mapfile -t prefixes < <(printf '%s\n' "${prefixes[@]}" | LC_ALL=C sort -u)
    for f in "$@"; do
        [ -f "$f" ] || { echo "FAILED: $f: no such file"; return 1; }
        for p in "${prefixes[@]}"; do
            n=$({ grep -a -o -F -- "$p" "$f" || :; } | wc -l)
            if [ "$n" -gt 0 ]; then
                echo "FAILED: $f holds $n path(s) under $p, e.g. $(grep -a -o -E -- "${p//./\\.}[[:alnum:]/._+-]{0,60}" "$f" | head -1)"
                hits=$((hits + n))
            fi
        done
    done
    [ "$hits" = 0 ] || return 1
    echo "SHIPPED_PATHS_DONE hits=0 files=$#"
}

if [ "${1:-}" = scan ]; then
    shift
    scan "$@"
    exit
fi

cd "$root"
target=${CARGO_TARGET_DIR:-$root/target}
mapfile -t shipped < <(cargo metadata --format-version 1 --no-deps --offline | python3 -c '
import json, sys
for p in json.load(sys.stdin)["packages"]:
    for t in p["targets"]:
        if {"cdylib", "staticlib"} & set(t["crate_types"]):
            print(p["name"], t["name"].replace("-", "_"))')
[ ${#shipped[@]} -gt 0 ] || { echo "FAILED: no cdylib or staticlib in the workspace"; exit 1; }
files=()
for row in "${shipped[@]}"; do
    pkg=${row% *} lib=${row#* }
    echo "### cargo build --release -p $pkg"
    cargo build --release -p "$pkg"
    for f in "$target/release/lib$lib.so" "$target/release/lib$lib.a"; do
        [ -f "$f" ] && files+=("$f")
    done
done
[ ${#files[@]} -gt 0 ] || { echo "FAILED: the release build left no shipped file"; exit 1; }
ls -l "${files[@]}"
scan "${files[@]}"
