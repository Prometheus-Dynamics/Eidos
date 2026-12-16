#!/usr/bin/env bash
# Cargo runner prefix for the emulated test lanes: runs "$@" (the qemu
# command and the test binary) holding one token of the pool in
# EIDOS_QEMU_TOKENS, a FIFO of one-byte tokens that scripts/ci-backend-lanes.sh
# fills, so side-by-side runs keep at most that many qemu processes going.
# Without EIDOS_QEMU_TOKENS it runs "$@" directly.
[ -n "${EIDOS_QEMU_TOKENS:-}" ] || exec "$@"
exec 4<>"$EIDOS_QEMU_TOKENS" || exit 125
IFS= read -r -n1 -u4 token || exit 125
# The token goes back however this ends (a signal exits through EXIT).
trap 'printf %s "$token" >&4' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP
"$@"
