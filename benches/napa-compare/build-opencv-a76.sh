#!/bin/sh
# Static OpenCV 5.0.0 for the comparison's aarch64 OpenCV runner (opencv_detect_bench), as
# build.sh's OPENCV_A76: zig 0.15.2 for aarch64-linux-musl, Cortex-A76, static, one
# pthreads pool, KleidiCV (NEON paths; its SVE2/SME2 paths off, as the A76 has neither) and
# carotene on, IPP/TBB/OpenMP/OpenCL off. BUILD_LIST adds
# geometry (solvePnP) to the detector's modules.
#
#   build-opencv-a76.sh SRC BUILD_DIR PREFIX
#
# SRC: OpenCV 5.0.0 source (tag 5.0.0, commit 40738fb1). OpenCV's CMake downloads KleidiCV's
# source into BUILD_DIR's cache during configure, as an OpenCV aarch64 build always does.
set -eu
SRC=$1; B=$2; P=$3
# No host package may enter the cross build: CMake's find root is an empty directory and
# zlib is OpenCV's bundled copy.
mkdir -p "$B/zig" "$B/no-host-root" "$P"
cat > "$B/zig/cc" <<'W'
#!/bin/sh
# -mcpu=cortex_a76 already sets the ISA: drop the -march flags KleidiCV adds, which zig rejects.
for a; do shift; case $a in -march=*) ;; *) set -- "$@" "$a" ;; esac; done
exec zig cc -target aarch64-linux-musl -mcpu=cortex_a76 "$@"
W
cat > "$B/zig/c++" <<'W'
#!/bin/sh
# -mcpu=cortex_a76 already sets the ISA: drop the -march flags KleidiCV adds, which zig rejects.
for a; do shift; case $a in -march=*) ;; *) set -- "$@" "$a" ;; esac; done
exec zig c++ -target aarch64-linux-musl -mcpu=cortex_a76 "$@"
W
cat > "$B/zig/ar" <<'W'
#!/bin/sh
exec zig ar "$@"
W
cat > "$B/zig/ranlib" <<'W'
#!/bin/sh
exec zig ranlib "$@"
W
chmod +x "$B/zig/cc" "$B/zig/c++" "$B/zig/ar" "$B/zig/ranlib"
cmake -S "$SRC" -B "$B/build" -G Ninja \
    -DCMAKE_SYSTEM_NAME=Linux -DCMAKE_SYSTEM_PROCESSOR=aarch64 \
    -DCMAKE_C_COMPILER="$B/zig/cc" -DCMAKE_CXX_COMPILER="$B/zig/c++" \
    -DCMAKE_AR="$B/zig/ar" -DCMAKE_RANLIB="$B/zig/ranlib" \
    -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$P" \
    -DCMAKE_FIND_ROOT_PATH="$B/no-host-root" -DCMAKE_FIND_ROOT_PATH_MODE_PROGRAM=NEVER \
    -DCMAKE_FIND_ROOT_PATH_MODE_INCLUDE=ONLY -DCMAKE_FIND_ROOT_PATH_MODE_LIBRARY=ONLY \
    -DCMAKE_FIND_ROOT_PATH_MODE_PACKAGE=ONLY -DBUILD_ZLIB=ON \
    -DBUILD_SHARED_LIBS=OFF -DBUILD_LIST=core,imgproc,imgcodecs,objdetect,geometry \
    -DWITH_PTHREADS_PF=ON -DWITH_IPP=OFF -DWITH_TBB=OFF -DWITH_OPENMP=OFF -DWITH_OPENCL=OFF \
    -DWITH_KLEIDICV=ON -DWITH_CAROTENE=ON -DKLEIDICV_ENABLE_SVE2=OFF -DKLEIDICV_ENABLE_SME2=OFF \
    -DWITH_JPEG=OFF -DWITH_PNG=OFF -DWITH_TIFF=OFF -DWITH_WEBP=OFF -DWITH_OPENJPEG=OFF \
    -DWITH_OPENEXR=OFF -DWITH_JASPER=OFF -DWITH_IMGCODEC_HDR=OFF -DWITH_ITT=OFF \
    -DWITH_GTK=OFF -DWITH_QT=OFF -DWITH_FFMPEG=OFF -DWITH_GSTREAMER=OFF -DWITH_V4L=OFF \
    -DBUILD_TESTS=OFF -DBUILD_PERF_TESTS=OFF -DBUILD_EXAMPLES=OFF -DBUILD_opencv_apps=OFF \
    -DBUILD_JAVA=OFF -DBUILD_opencv_python3=OFF -DOPENCV_GENERATE_PKGCONFIG=OFF
cmake --build "$B/build" -j "${JOBS:-6}"
cmake --install "$B/build"
echo "OpenCV 5.0.0 aarch64 static installed in $P"
