#!/usr/bin/env bash
# Cross-build the OpenCV 5.0.0 reference for the aarch64 board (the board: aarch64,
# Buildroot glibc 2.41, libstdc++.so.6.0.33) on a Fedora x86_64 host.
#
# Route (the host has no aarch64 C++ runtime of its own):
#   * C library: the Fedora aarch64 glibc sysroot package
#     (sysroot-aarch64-fc43-glibc, glibc 2.42). Binaries link glibc
#     dynamically so the tools/heap_counter LD_PRELOAD shim can interpose
#     malloc; the script fails if anything needs a symbol newer than GLIBC_2.41.
#   * C++ runtime: libstdc++ headers and libstdc++.a plus libgcc_eh.a from the
#     signed Fedora aarch64 RPMs matching the cross g++ major version, linked
#     statically, so the board's older libstdc++.so.6 is never used.
#   * OpenCV itself: static libraries, default aarch64 configuration (NEON
#     baseline, stock HALs), pthreads parallel framework, no IPP (x86 only).
#
# Outputs under the install prefix:
#   eidos-reference-provenance.txt  build provenance
#   eidos-aarch64-toolchain.env     CXX/CXXFLAGS/LDFLAGS/CC for the runner, the
#                                   heap shim and the aarch64-gnu Rust linker
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
opencv_version="5.0.0"
opencv_commit="40738fb16ceddb5fb3fea747585f7ce6abb0605b"
# Root of the OpenCV source, build, install and toolchain trees. Set
# EIDOS_OPENCV_ROOT or pass --stable-root; the per-tree flags override it.
stable_root="${EIDOS_OPENCV_ROOT:-}"
source_dir=""
build_dir=""
install_dir=""
toolchain_dir=""
sysroot="/usr/aarch64-redhat-linux/sys-root/fc43"
cross_prefix="aarch64-linux-gnu-"
max_glibc="2.41"
jobs="$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)"

usage() {
  cat <<'EOF'
Usage: scripts/build-opencv5-aarch64.sh [options]

  --stable-root PATH    Root for the trees below (default: $EIDOS_OPENCV_ROOT)
  --source-dir PATH     OpenCV 5.0.0 checkout (cloned when missing)
  --build-dir PATH      CMake build tree
  --install-dir PATH    Install prefix (default: ROOT/opencv-5.0.0-aarch64-install)
  --toolchain-dir PATH  Where the aarch64 libstdc++/libgcc RPMs are unpacked
                        (default: ROOT/aarch64-toolchain)
  --sysroot PATH        aarch64 glibc sysroot (default: Fedora fc43 sysroot)
  --jobs N              Parallel build jobs
  -h, --help            Show this help
EOF
}

while (($# > 0)); do
  case "$1" in
    --stable-root) stable_root="$2"; shift 2 ;;
    --source-dir) source_dir="$2"; shift 2 ;;
    --build-dir) build_dir="$2"; shift 2 ;;
    --install-dir) install_dir="$2"; shift 2 ;;
    --toolchain-dir) toolchain_dir="$2"; shift 2 ;;
    --sysroot) sysroot="$2"; shift 2 ;;
    --jobs) jobs="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "error: unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

: "${stable_root:?set EIDOS_OPENCV_ROOT or pass --stable-root}"
source_dir="${source_dir:-$stable_root/opencv-$opencv_version-src}"
build_dir="${build_dir:-$stable_root/opencv-$opencv_version-aarch64-build}"
install_dir="${install_dir:-$stable_root/opencv-$opencv_version-aarch64-install}"
toolchain_dir="${toolchain_dir:-$stable_root/aarch64-toolchain}"

for tool in "${cross_prefix}gcc" "${cross_prefix}g++" cmake ninja dnf rpm rpm2cpio cpio; do
  command -v "$tool" >/dev/null || { echo "error: $tool is required" >&2; exit 1; }
done
if [[ ! -f "$sysroot/usr/lib64/libc.so.6" ]]; then
  echo "error: aarch64 glibc sysroot missing: $sysroot (dnf install sysroot-aarch64-fc43-glibc)" >&2
  exit 1
fi

gcc_major="$("${cross_prefix}g++" -dumpversion | cut -d. -f1)"
triple_dir="aarch64-redhat-linux"
stage="$toolchain_dir/stage"
cxx_include="$stage/usr/include/c++/$gcc_major"
gcc_lib="$stage/usr/lib/gcc/$triple_dir/$gcc_major"

# 1. aarch64 C++ runtime from signed Fedora RPMs (same GCC major as the cross g++).
if [[ ! -f "$gcc_lib/libstdc++.a" || ! -f "$gcc_lib/libgcc_eh.a" || ! -e "$stage/lib64/libgcc_s.so.1" ]]; then
  rpm_dir="$toolchain_dir/rpms"
  mkdir -p "$rpm_dir" "$stage"
  rm -f "$rpm_dir"/*.rpm
  dnf download --forcearch=aarch64 --destdir "$rpm_dir" \
    libstdc++-devel libstdc++-static libgcc gcc
  for package in "$rpm_dir"/*.rpm; do
    if [[ "$(rpm -qp --qf '%{VERSION}' "$package" | cut -d. -f1)" != "$gcc_major" ]]; then
      echo "error: $package does not match the cross g++ major version $gcc_major" >&2
      exit 1
    fi
  done
  rpm -K "$rpm_dir"/*.rpm
  if rpm -K "$rpm_dir"/*.rpm | grep -qv 'digests signatures OK'; then
    echo "error: an aarch64 RPM failed signature verification" >&2
    exit 1
  fi
  for package in "$rpm_dir"/*.rpm; do
    rpm2cpio "$package" | (cd "$stage" && cpio -idm --quiet)
  done
fi
for required in "$cxx_include/vector" "$cxx_include/$triple_dir/bits/c++config.h" \
  "$gcc_lib/libstdc++.a" "$gcc_lib/libgcc_eh.a" "$stage/lib64/libgcc_s.so.1"; do
  [[ -e "$required" ]] || { echo "error: missing $required" >&2; exit 1; }
done
# Rust's aarch64-gnu std links -lgcc_s; give the linker an unversioned name.
ln -sfn libgcc_s.so.1 "$stage/lib64/libgcc_s.so"

cxxflags="-isystem $cxx_include -isystem $cxx_include/$triple_dir -isystem $cxx_include/backward"
ldflags="-L$gcc_lib -static-libstdc++ -static-libgcc"
toolchain_file="$toolchain_dir/aarch64-glibc.toolchain.cmake"
mkdir -p "$toolchain_dir"
cat >"$toolchain_file" <<EOF
set(CMAKE_SYSTEM_NAME Linux)
set(CMAKE_SYSTEM_PROCESSOR aarch64)
set(CMAKE_C_COMPILER ${cross_prefix}gcc)
set(CMAKE_CXX_COMPILER ${cross_prefix}g++)
set(CMAKE_SYSROOT $sysroot)
set(CMAKE_CXX_FLAGS_INIT "$cxxflags")
set(CMAKE_EXE_LINKER_FLAGS_INIT "$ldflags")
set(CMAKE_SHARED_LINKER_FLAGS_INIT "$ldflags")
# The cross g++ is a kernel-only build: it never adds libgcc_eh itself.
set(CMAKE_CXX_STANDARD_LIBRARIES "-lgcc_eh")
set(CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER)
set(CMAKE_FIND_ROOT_PATH_MODE_LIBRARY ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_INCLUDE ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_PACKAGE ONLY)
EOF

# 2. OpenCV source (same pinned commit as the x86_64 reference).
if [[ ! -d "$source_dir/.git" ]]; then
  git clone --depth 1 --branch "$opencv_version" https://github.com/opencv/opencv.git "$source_dir"
fi
actual_commit="$(git -C "$source_dir" rev-parse HEAD)"
if [[ "$actual_commit" != "$opencv_commit" ]]; then
  echo "error: OpenCV checkout is $actual_commit, expected $opencv_commit" >&2
  exit 1
fi

# 3. Default aarch64 configuration; only features the runner cannot use are off.
cmake -S "$source_dir" -B "$build_dir" -G Ninja \
  -DCMAKE_TOOLCHAIN_FILE="$toolchain_file" \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_INSTALL_PREFIX="$install_dir" \
  -DBUILD_LIST=core,imgproc,imgcodecs \
  -DBUILD_SHARED_LIBS=OFF \
  -DBUILD_TESTS=OFF \
  -DBUILD_PERF_TESTS=OFF \
  -DBUILD_EXAMPLES=OFF \
  -DBUILD_opencv_apps=OFF \
  -DBUILD_JAVA=OFF \
  -DBUILD_opencv_python3=OFF \
  -DBUILD_opencv_python_bindings_generator=OFF \
  -DBUILD_opencv_js=OFF \
  -DOPENCV_GENERATE_PKGCONFIG=ON \
  -DWITH_IPP=OFF \
  -DWITH_ITT=OFF \
  -DWITH_TBB=OFF \
  -DWITH_OPENMP=OFF \
  -DWITH_OPENCL=OFF \
  -DWITH_FFMPEG=OFF \
  -DWITH_GSTREAMER=OFF \
  -DWITH_GTK=OFF \
  -DWITH_QT=OFF \
  -DWITH_V4L=OFF \
  -DWITH_JPEG=OFF \
  -DWITH_PNG=OFF \
  -DWITH_TIFF=OFF \
  -DWITH_WEBP=OFF \
  -DWITH_OPENJPEG=OFF \
  -DWITH_JASPER=OFF \
  -DWITH_OPENEXR=OFF \
  -DWITH_AVIF=OFF \
  -DWITH_JPEGXL=OFF
cmake --build "$build_dir" --target install -j "$jobs"

pkgconfig_dir="$install_dir/lib/pkgconfig"
[[ -f "$pkgconfig_dir/opencv5.pc" ]] || pkgconfig_dir="$install_dir/lib64/pkgconfig"
[[ -f "$pkgconfig_dir/opencv5.pc" ]] || { echo "error: opencv5.pc missing under $install_dir" >&2; exit 1; }

# 4. Link probe: a static-C++ program against the install must need nothing
# newer than the board's glibc.
probe_dir="$build_dir/eidos-link-probe"
mkdir -p "$probe_dir"
cat >"$probe_dir/probe.cpp" <<'EOF'
#include <opencv2/core.hpp>
#include <opencv2/imgproc.hpp>
#include <iostream>
int main() {
    cv::Mat a(64, 64, CV_8UC3, cv::Scalar(1, 2, 3)), b;
    cv::cvtColor(a, b, cv::COLOR_RGB2GRAY);
    std::cout << cv::getBuildInformation().size() << ' ' << cv::sum(b)[0] << '\n';
}
EOF
cflags="$(PKG_CONFIG_SYSROOT_DIR= PKG_CONFIG_LIBDIR="$pkgconfig_dir" pkg-config --cflags opencv5)"
libs="$(PKG_CONFIG_SYSROOT_DIR= PKG_CONFIG_LIBDIR="$pkgconfig_dir" pkg-config --libs --static opencv5)"
# shellcheck disable=SC2086
"${cross_prefix}g++" --sysroot="$sysroot" $cxxflags -std=c++17 -O2 "$probe_dir/probe.cpp" \
  -o "$probe_dir/probe" $cflags -Wl,--start-group $libs -Wl,--end-group $ldflags -lpthread -ldl -lgcc_eh
too_new="$("${cross_prefix}objdump" -T "$probe_dir/probe" | grep -oE 'GLIBC_[0-9.]+' | sort -uV |
  awk -v max="$max_glibc" '{ split(substr($0, 7), v, "."); split(max, m, ".");
    if (v[1] > m[1] || (v[1] == m[1] && v[2] > m[2])) print }')"
if [[ -n "$too_new" ]]; then
  echo "error: probe needs glibc symbols newer than $max_glibc: $too_new" >&2
  exit 1
fi
if "${cross_prefix}readelf" -d "$probe_dir/probe" | grep -q 'libstdc++'; then
  echo "error: probe links libstdc++ dynamically" >&2
  exit 1
fi

cat >"$install_dir/eidos-aarch64-toolchain.env" <<EOF
EIDOS_AARCH64_SYSROOT=$sysroot
EIDOS_AARCH64_CC=${cross_prefix}gcc
EIDOS_AARCH64_CXX=${cross_prefix}g++
EIDOS_AARCH64_CXXFLAGS=--sysroot=$sysroot $cxxflags
EIDOS_AARCH64_LDFLAGS=--sysroot=$sysroot $ldflags -lpthread -ldl -lgcc_eh
EIDOS_AARCH64_RUST_LINK_ARGS=--sysroot=$sysroot -L$stage/lib64
EIDOS_AARCH64_PKG_CONFIG_LIBDIR=$pkgconfig_dir
EIDOS_AARCH64_OPENCV_CFLAGS=$cflags
EIDOS_AARCH64_OPENCV_LIBS=-Wl,--start-group $libs -Wl,--end-group
EIDOS_AARCH64_MAX_GLIBC=$max_glibc
EOF

cat >"$install_dir/eidos-reference-provenance.txt" <<EOF
format=eidos-opencv-reference-v1
opencv_version=$opencv_version
opencv_git_commit=$opencv_commit
opencv_git_tag=$opencv_version
source_repository=https://github.com/opencv/opencv.git
source_dir=$source_dir
build_dir=$build_dir
install_dir=$install_dir
pkg_config_path=$pkgconfig_dir
pkg_config_name=opencv5
build_type=Release
build_list=core,imgproc,imgcodecs
target=aarch64-linux-gnu
libraries=static
parallel_framework=pthreads
with_ipp=false
with_opencl=false
sysroot=$sysroot
sysroot_package=$(rpm -qf "$sysroot/usr/lib64/libc.so.6" 2>/dev/null || echo unknown)
cxx_runtime=static libstdc++ $(basename "$(ls "$toolchain_dir"/rpms/libstdc++-static-*.rpm 2>/dev/null | head -n1)" .rpm)
max_glibc_symbol=$max_glibc
cmake=$(cmake --version | sed -n '1p')
cxx=$("${cross_prefix}g++" --version | sed -n '1p')
script=scripts/build-opencv5-aarch64.sh
EOF

echo "OpenCV aarch64 reference: $install_dir"
echo "Toolchain env: $install_dir/eidos-aarch64-toolchain.env"
echo "Repository: $repo_root"
