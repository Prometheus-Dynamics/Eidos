#!/usr/bin/env bash
# Fails if a library crate names a downstream app, board or product. Names in
# code are allowed where they are what makes a thing work; what is not wanted
# is a library solving something for one named product when the general form
# can be built. So the check covers the layers that must stay general: the
# library crates under crates/. The Daedalus nodes and plugin
# (crates/daedalus, crates/daedalus-plugin), the benches, the docs, the
# scripts and the tools may name what they serve or measure. In the library
# crates say "the dev board", "the recorded test video", "rig" or "reference
# frame" instead.
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

pattern='helios|photonvision|\brobot\b|\bfrc\b|wpilib|alliance|\bfmap\b'
if git grep -IniE "$pattern" -- crates \
    ':!crates/daedalus/' ':!crates/daedalus-plugin/' ':!crates/benches/'; then
    echo "error: product names found in a library crate (above); use general terms there" >&2
    exit 1
fi
echo "No product names in the library crates."
