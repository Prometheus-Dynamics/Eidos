#!/bin/sh
# The landing gate: runs the lanes a change needs and records what ran
# (scripts/gate.py has the details).
#   scripts/gate.sh [--lanes LIST] [--drop LANE:REASON]... [--same-output] [--dry-run]
#     --same-output: step:same-detections as a commit trailer `Output: unchanged` asks
#   scripts/gate.sh --only LANES   # exactly these lanes; the rest are recorded as behind
#   scripts/gate.sh --check-only [LANES]  # pre-gate clippy -D warnings + test builds (no qemu)
#   scripts/gate.sh --catch-up     # the behind lanes, on a clean checkout of origin/dev
#   scripts/gate.sh --trailer      # the commit trailers of this tree's green run
cd "$(dirname "$0")/.." || exit 2
case "${1:-}" in
    --trailer) exec python3 scripts/gate.py trailer ;;
esac
exec python3 scripts/gate.py run "$@"
