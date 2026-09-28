#!/usr/bin/env bash
# Build the LD_PRELOAD heap counter used by the Myra/OpenCV heap pass.
#
#   tools/heap_counter/build.sh OUT_DIR          # builds OUT_DIR/libheap_counter.so
#   tools/heap_counter/build.sh --test OUT_DIR   # also builds and runs the selftest
#
# CC defaults to cc. glibc only.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
run_test=0
if [[ "${1:-}" == "--test" ]]; then
  run_test=1
  shift
fi
if (($# != 1)); then
  echo "usage: $0 [--test] OUT_DIR" >&2
  exit 2
fi
out_dir="$1"
mkdir -p "$out_dir"
cc="${CC:-cc}"

"$cc" -std=c11 -O2 -Wall -Wextra -Werror -fPIC -shared \
  -fvisibility=hidden \
  -o "$out_dir/libheap_counter.so" "$here/heap_counter.c"

if ((run_test)); then
  "$cc" -std=c11 -O1 -Wall -Wextra -Werror -fno-builtin \
    -o "$out_dir/heap_counter_selftest" "$here/heap_counter_selftest.c" -ldl -lpthread
  if "$out_dir/heap_counter_selftest" 2>/dev/null; then
    echo "error: selftest passed without the shim preloaded" >&2
    exit 1
  fi
  LD_PRELOAD="$out_dir/libheap_counter.so" "$out_dir/heap_counter_selftest"
fi
echo "$out_dir/libheap_counter.so"
