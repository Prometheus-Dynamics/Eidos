#!/usr/bin/env bash
# The loader plugin builds as a cdylib, loads with daedalus_loader, and joins a
# registry: crates/daedalus/tests/dylib_load.rs, which is #[ignore]d in plain test
# runs because it starts its own cargo build of eidos-daedalus-plugin.
#
#   check-dylib-load.sh
#
# The last line, `DYLIB_LOAD_DONE`, comes only when the test passed. The gate runs it
# as step:dylib-load on a full run, when this script changes, and when a crate
# eidos-daedalus-plugin builds from changes (docs/gate.md).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd -P)
cd "$root"
echo "### cargo test -p eidos-daedalus --features dylib --test dylib_load -- --ignored"
cargo test -p eidos-daedalus --features dylib --test dylib_load -- --ignored
echo "DYLIB_LOAD_DONE"
