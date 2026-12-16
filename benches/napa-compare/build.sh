#!/bin/sh
# Builds the comparison's runners for the desktop (x86) and the CM5 (aarch64 musl, static,
# Cortex-A76), from sources outside the Eidos repo. No NAPA code is in this repo: NAPA's
# C core is compiled from the checkout given in NAPA_SRC and linked into
# napa_detect_bench, which therefore stays out of the repo too (GPLv3).
#
#   build.sh OUT_DIR
#
# Environment:
#   NAPA_SRC      NAPA source (https://github.com/zwatx/NAPA; the runner follows v0.6.2,
#                 a9311ea76d1be809c56e2d3ad3807a34e593317d, whose napa_params has split_touching;
#                 de613adc and older lack it and are refused at run time). Compiled as NAPA's own CMake and
#                 setup.py do: -O3 -std=c99 -fvisibility=hidden -fno-wrapv. SIMD is NAPA's
#                 default: SSE2 (+ runtime SSSE3) on x86-64, NEON on aarch64.
#   NAPA_COMPARE_REFS  1 also builds the AprilTag and OpenCV runners (the final check's
#                 references); without it only NAPA and Eidos are built, and the four
#                 variables below are not needed.
#   APRILTAG_SRC  AprilTag v3.4.5 source (commit 94be783968e5091bcc9972c72c84fd63efce2935).
#   APRILTAG_A76  that source's static aarch64 libapriltag.a (CMake Release, -O3,
#                 zig cc -target aarch64-linux-musl -mcpu=cortex_a76).
#   OPENCV_X86, OPENCV_A76  OpenCV 5.0.0 (40738fb1) static install prefixes, BUILD_LIST
#                 core,imgproc,imgcodecs,objdetect, one thread pool (pthreads), IPP/TBB/OpenMP/
#                 OpenCL off; the aarch64 one with zig 0.15.2 for aarch64-linux-musl,
#                 cortex_a76, KleidiCV and carotene on.
#   EIDOS_REPO    the Eidos checkout [this script's repo]; CARGO_TARGET_DIR as usual.
#   ZIG_A76_LINK  linker wrapper for the Rust aarch64 musl build (drops cargo's
#                 --fix-cortex-a53 flags, then `zig cc -target aarch64-linux-musl -mcpu=cortex_a76`).
# Writes OUT_DIR/x86/* and OUT_DIR/a76/*, and OUT_DIR/SHA256SUMS.
set -eu
OUT=$1
HERE=$(cd "$(dirname "$0")" && pwd)
EIDOS_REPO=${EIDOS_REPO:-$(cd "$HERE/../.." && pwd)}
R=$HERE/runners
N=$NAPA_SRC/src/napa_vision/_native
A=${APRILTAG_SRC:-}
ZA="zig cc -target aarch64-linux-musl -mcpu=cortex_a76"
mkdir -p "$OUT/x86/at" "$OUT/a76"
NAPA_FLAGS="-O3 -std=c99 -fvisibility=hidden -fno-wrapv"

# NAPA
gcc $NAPA_FLAGS -c "$N/napa_core.c" -o "$OUT/x86/napa_core.o"
gcc -O3 -std=c99 -I"$N" -c "$R/napa_detect_bench.c" -o "$OUT/x86/napa_runner.o"
gcc "$OUT/x86/napa_core.o" "$OUT/x86/napa_runner.o" -lm -o "$OUT/x86/napa_detect_bench"
$ZA $NAPA_FLAGS -c "$N/napa_core.c" -o "$OUT/a76/napa_core.o"
$ZA -O3 -std=c99 -I"$N" -c "$R/napa_detect_bench.c" -o "$OUT/a76/napa_runner.o"
$ZA -static "$OUT/a76/napa_core.o" "$OUT/a76/napa_runner.o" -lm -o "$OUT/a76/napa_detect_bench"

if [ "${NAPA_COMPARE_REFS:-0}" = 1 ]; then
# AprilTag
(cd "$OUT/x86/at" && gcc -O3 -c -I"$A" "$A/apriltag.c" "$A/apriltag_quad_thresh.c" "$A/tag36h11.c" "$A"/common/*.c)
gcc -O3 -I"$A" "$R/apriltag_detect_bench.c" "$OUT"/x86/at/*.o -lm -lpthread -o "$OUT/x86/apriltag_detect_bench"
$ZA -O3 -I"$A" -static "$R/apriltag_detect_bench.c" "$APRILTAG_A76" -lm -lpthread -o "$OUT/a76/apriltag_detect_bench"

# OpenCV
CVLIBS="-lopencv_objdetect -lopencv_features -lopencv_flann -lopencv_geometry -lopencv_imgproc -lopencv_core"
g++ -O3 -I"$OPENCV_X86/include/opencv5" "$R/opencv_detect_bench.cpp" -L"$OPENCV_X86/lib64" \
    -Wl,--start-group $CVLIBS "$OPENCV_X86/lib64/opencv5/3rdparty/liblibclapack.a" -Wl,--end-group \
    -lz -lpthread -ldl -o "$OUT/x86/opencv_detect_bench"
zig c++ -target aarch64-linux-musl -mcpu=cortex_a76 -O3 -static -I"$OPENCV_A76/include/opencv5" \
    "$R/opencv_detect_bench.cpp" -L"$OPENCV_A76/lib" $CVLIBS -L"$OPENCV_A76/lib/opencv5/3rdparty" \
    -lkleidicv_hal -lkleidicv_thread -lkleidicv -ltegra_hal -llibclapack -lzlib -lpthread \
    -o "$OUT/a76/opencv_detect_bench"

fi

# Eidos (the tracked detector node's default, see crates/benches/src/bin/tag_compare_bench.rs)
T=${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}
(cd "$EIDOS_REPO" && cargo build --release -p eidos-benches --features graph,simd,x86 --bin tag_compare_bench)
cp "$T/release/tag_compare_bench" "$OUT/x86/"
(cd "$EIDOS_REPO" && RUSTFLAGS="-C target-cpu=cortex-a76 -C link-self-contained=no" \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=${ZIG_A76_LINK:?set ZIG_A76_LINK} \
    cargo build --release --target aarch64-unknown-linux-musl -p eidos-benches --features graph,neon,simd \
    --bin tag_compare_bench)
cp "$T/aarch64-unknown-linux-musl/release/tag_compare_bench" "$OUT/a76/"
command -v llvm-strip > /dev/null && llvm-strip "$OUT"/a76/*_bench
(cd "$OUT" && sha256sum x86/*_bench a76/*_bench > SHA256SUMS)
cat "$OUT/SHA256SUMS"
