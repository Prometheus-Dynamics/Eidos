#!/bin/sh
# Cargo runner for 32-bit ARM test binaries: runs them under qemu-user on a
# Cortex-A7 with NEON (the Flame class core) unless ARM_QEMU_CPU says
# otherwise. For the scalar fallback build with the backend-test-override feature and
# set EIDOS_ARMV7_NEON=0: qemu-user has no
# ARMv7 core with the 32 VFP registers but without NEON, and the toolchain's
# runtime (compiler-rt) uses d16-d31, so `-cpu cortex-a7,neon=off,vfp-d32=off`
# dies on SIGILL.
# Set it with CARGO_TARGET_ARMV7_UNKNOWN_LINUX_MUSLEABIHF_RUNNER=$PWD/scripts/qemu-arm.sh
# and link with rust-lld (-C linker=rust-lld -C linker-flavor=ld.lld).
exec qemu-arm-static -cpu "${ARM_QEMU_CPU:-cortex-a7}" "$@"
