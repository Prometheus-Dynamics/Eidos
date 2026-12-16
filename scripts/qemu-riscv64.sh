#!/bin/sh
# Cargo runner for riscv64 test binaries: runs them under qemu-user with the
# V extension (VLEN 128, the K230 class core) unless RVV_QEMU_CPU says
# otherwise. RVV_QEMU_CPU="rv64,v=false" runs the scalar fallback paths.
# Set it with CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_MUSL_RUNNER=$PWD/scripts/qemu-riscv64.sh
# (the linker is set the same way, as for the aarch64 qemu lanes).
exec qemu-riscv64-static -cpu "${RVV_QEMU_CPU:-rv64,v=true,vlen=128}" "$@"
