#!/bin/bash
# Cargo runner that executes an aarch64 binary on a remote board over ssh.
#
#   export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
#   export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER=scripts/aarch64-remote-runner.sh
#   cargo test --target aarch64-unknown-linux-musl --no-default-features --features neon
#
# EIDOS_AARCH64_HOST (required, e.g. root@<board>) is the ssh destination and
# EIDOS_AARCH64_DIR (default /tmp/eidos-dev) its scratch directory. The
# binary runs from that directory, so relative output paths land there.
# Tests run two threads at a time (EIDOS_AARCH64_TEST_THREADS): the aarch64 board has
# 2 GB of RAM. Available memory is logged locally every 5 s under
# target/aarch64-remote-logs so evidence survives a board reset.
set -euo pipefail
host="${EIDOS_AARCH64_HOST:?set EIDOS_AARCH64_HOST to the board ssh destination, e.g. root@<board>}"
dir="${EIDOS_AARCH64_DIR:-/tmp/eidos-dev}"
threads="${EIDOS_AARCH64_TEST_THREADS:-2}"
bin="$1"
shift
name=$(basename "$bin")
log_dir="$(cd "$(dirname "$0")/.." && pwd)/target/aarch64-remote-logs"
mkdir -p "$log_dir"
ssh_opts=(-o BatchMode=yes -o ServerAliveInterval=15 -o ServerAliveCountMax=4)

tar -C "$(dirname "$bin")" -cf - "$name" |
    ssh "${ssh_opts[@]}" "$host" "mkdir -p '$dir' && tar -C '$dir' -xf -"
ssh "${ssh_opts[@]}" "$host" \
    'while true; do date +%T; grep -E "MemAvailable|SwapFree" /proc/meminfo; sleep 5; done' \
    </dev/null >"$log_dir/$name.mem.log" 2>&1 &
monitor=$!
trap 'kill "$monitor" 2>/dev/null || true' EXIT
args=$(printf '%q ' "$@")
ssh "${ssh_opts[@]}" "$host" \
    "cd '$dir' && RUST_TEST_THREADS=$threads ./$name $args </dev/null; rc=\$?; rm -f ./$name; exit \$rc"
