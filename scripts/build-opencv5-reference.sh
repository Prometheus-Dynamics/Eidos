#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
opencv_version="5.0.0"
opencv_commit="40738fb16ceddb5fb3fea747585f7ce6abb0605b"
source_dir="$repo_root/target/opencv-$opencv_version-src"
build_dir="$repo_root/target/opencv-$opencv_version-build"
install_dir="$repo_root/target/opencv-$opencv_version-install"
jobs="$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)"
verify_only=0
parallel_framework="openmp"

usage() {
  cat <<'EOF'
Usage: scripts/build-opencv5-reference.sh [options]

Builds the exact OpenCV 5.0.0 reference used by the Eidos scalar/format
benchmark under target/. It never installs into the host system.

  --source-dir PATH   Source checkout (default: target/opencv-5.0.0-src)
  --build-dir PATH    CMake build tree (default: target/opencv-5.0.0-build)
  --install-dir PATH  Isolated prefix (default: target/opencv-5.0.0-install)
  --jobs N            Parallel build jobs (default: online CPU count)
  --parallel-framework openmp|pthreads
                      OpenCV parallel_for_ backend (default: openmp). pthreads
                      is what a stock OpenCV build uses when OpenMP/TBB are off.
  --verify-only       Verify an existing checkout/install without rebuilding
  -h, --help          Show this help
EOF
}

need_value() {
  if (($# < 2)); then
    echo "error: $1 requires a value" >&2
    exit 2
  fi
}

absolute_path() {
  local path="$1"
  if [[ "$path" == /* ]]; then
    printf '%s\n' "$path"
  else
    printf '%s/%s\n' "$PWD" "$path"
  fi
}

while (($# > 0)); do
  case "$1" in
    --source-dir)
      need_value "$@"
      source_dir="$(absolute_path "$2")"
      shift 2
      ;;
    --build-dir)
      need_value "$@"
      build_dir="$(absolute_path "$2")"
      shift 2
      ;;
    --install-dir)
      need_value "$@"
      install_dir="$(absolute_path "$2")"
      shift 2
      ;;
    --jobs)
      need_value "$@"
      jobs="$2"
      shift 2
      ;;
    --parallel-framework)
      need_value "$@"
      parallel_framework="$2"
      shift 2
      ;;
    --verify-only)
      verify_only=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if ! [[ "$jobs" =~ ^[1-9][0-9]*$ ]]; then
  echo "error: --jobs must be a positive integer" >&2
  exit 2
fi

case "$parallel_framework" in
  openmp) with_openmp=ON; parallel_label=OpenMP ;;
  pthreads) with_openmp=OFF; parallel_label=pthreads ;;
  *)
    echo "error: --parallel-framework must be openmp or pthreads" >&2
    exit 2
    ;;
esac

if ((verify_only == 0)); then
  if [[ ! -d "$source_dir/.git" ]]; then
    git clone --depth 1 --branch "$opencv_version" \
      https://github.com/opencv/opencv.git "$source_dir"
  fi
fi

if [[ ! -d "$source_dir/.git" ]]; then
  echo "error: OpenCV source checkout is missing: $source_dir" >&2
  exit 1
fi

actual_commit="$(git -C "$source_dir" rev-parse HEAD)"
if [[ "$actual_commit" != "$opencv_commit" ]]; then
  echo "error: OpenCV checkout is $actual_commit, expected $opencv_commit" >&2
  exit 1
fi

if ((verify_only == 0)); then
  cmake -S "$source_dir" -B "$build_dir" -G Ninja \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_INSTALL_PREFIX="$install_dir" \
    -DBUILD_LIST=core,imgproc,imgcodecs \
    -DBUILD_SHARED_LIBS=ON \
    -DBUILD_TESTS=OFF \
    -DBUILD_PERF_TESTS=OFF \
    -DBUILD_EXAMPLES=OFF \
    -DBUILD_opencv_apps=OFF \
    -DBUILD_JAVA=OFF \
    -DBUILD_opencv_java=OFF \
    -DBUILD_opencv_python3=OFF \
    -DBUILD_opencv_python_bindings_generator=OFF \
    -DBUILD_opencv_js=OFF \
    -DOPENCV_GENERATE_PKGCONFIG=ON \
    -DWITH_IPP=ON \
    -DWITH_ITT=OFF \
    -DWITH_TBB=OFF \
    -DWITH_OPENMP="$with_openmp" \
    -DWITH_OPENCL=OFF \
    -DWITH_FFMPEG=OFF \
    -DWITH_GSTREAMER=OFF \
    -DWITH_GTK=OFF \
    -DWITH_QT=OFF \
    -DWITH_JPEG=OFF \
    -DWITH_PNG=OFF \
    -DWITH_TIFF=OFF \
    -DWITH_WEBP=OFF \
    -DWITH_OPENJPEG=OFF \
    -DWITH_JASPER=OFF \
    -DWITH_OPENEXR=OFF
  cmake --build "$build_dir" --target install -j "$jobs"
fi

pkgconfig_dir="$install_dir/lib64/pkgconfig"
if [[ ! -f "$pkgconfig_dir/opencv5.pc" ]]; then
  pkgconfig_dir="$install_dir/lib/pkgconfig"
fi
if [[ ! -f "$pkgconfig_dir/opencv5.pc" ]]; then
  echo "error: isolated opencv5.pc is missing under $install_dir" >&2
  exit 1
fi

if [[ ! -f "$build_dir/CMakeCache.txt" ]] \
  || ! grep -qx 'WITH_IPP:BOOL=ON' "$build_dir/CMakeCache.txt"; then
  echo "error: OpenCV reference was not configured with Intel IPP enabled" >&2
  exit 1
fi
if [[ ! -f "$build_dir/CMakeVars.txt" ]] \
  || ! grep -qx 'HAVE_IPP=1' "$build_dir/CMakeVars.txt"; then
  echo "error: OpenCV reference requested IPP but did not integrate it" >&2
  exit 1
fi

version="$(PKG_CONFIG_PATH="$pkgconfig_dir" pkg-config --modversion opencv5)"
if [[ "$version" != "$opencv_version" ]]; then
  echo "error: isolated pkg-config reports OpenCV $version, expected $opencv_version" >&2
  exit 1
fi
ipp_version="$(sed -n 's/^IPP_VERSION_STR=//p' "$build_dir/CMakeVars.txt" | head -n 1)"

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
parallel_framework=$parallel_label
with_ipp=true
ipp_version=$ipp_version
with_opencl=false
cmake=$(cmake --version | sed -n '1p')
cxx=$(${CXX:-c++} --version | sed -n '1p')
EOF

echo "OpenCV reference: $version ($opencv_commit)"
echo "PKG_CONFIG_PATH=$pkgconfig_dir"
echo "OPENCV_PKG_CONFIG_NAME=opencv5"
echo "Provenance: $install_dir/eidos-reference-provenance.txt"
