#!/usr/bin/env bash
# pool-slots.sh N CMD...: run CMD holding N job slots of the gate's pool for its whole
# run, with its test threads capped at N (RUST_TEST_THREADS), so host test binaries
# count against the one budget the gate shares between its tracks (scripts/gate.py).
# Outside the gate (no EIDOS_QEMU_TOKENS) it runs CMD unchanged.
n=${1:?usage: pool-slots.sh N CMD...}
shift
[ -n "${EIDOS_QEMU_TOKENS:-}" ] || exec "$@"
exec 4<>"$EIDOS_QEMU_TOKENS" || exit 125
tokens=""
while [ "${#tokens}" -lt "$n" ]; do
    IFS= read -r -n1 -u4 t || exit 125
    tokens+=${t:-+}
done
trap 'printf %s "$tokens" >&4' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP
RUST_TEST_THREADS=$n "$@"
