#!/usr/bin/env bash
# The gate's content keys (scripts/gate_keys.py) leave out every environment
# variable starting with EIDOS_GATE_ or EIDOS_LANES_: the gate's and the
# lanes' own settings. That is only right while no code under crates/ (tests,
# benches, build scripts, libraries) reads one; this check fails if any does.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
pattern='(env::var(_os)?|option_env!|env!)[[:space:]]*\([[:space:]]*"EIDOS_((GATE|LANES)_|AREA")'
if hits=$(git ls-files -z --cached --others --exclude-standard -- 'crates/*.rs' \
    | xargs -0 -r grep -nE "$pattern" --); then
    echo "These read an EIDOS_GATE_/EIDOS_LANES_ variable, which the gate's content keys leave out:" >&2
    echo "$hits" >&2
    exit 1
fi
