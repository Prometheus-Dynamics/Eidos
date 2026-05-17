#!/usr/bin/env bash
set -euo pipefail

TARGET="${TARGET:-root@172.31.250.1}"
PASSWORD="${PASSWORD:-root}"
DATA_ROOT="${DATA_ROOT:-/var/lib/helios}"
WORK_ROOT="${WORK_ROOT:-${DATA_ROOT}/eidos-opencv-neon}"
LOCAL_OPENCV_SRC="${LOCAL_OPENCV_SRC:-/run/media/sozo/bd1d96d9-fa81-4fac-b25e-193cfcac2dcb/opencv-4.13.0}"
LOCAL_EIDOS_ROOT="${LOCAL_EIDOS_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
SSH_OPTS=(
  -o ConnectTimeout=10
  -o ConnectionAttempts=1
  -o PreferredAuthentications=password
  -o PubkeyAuthentication=no
  -o StrictHostKeyChecking=no
  -o UserKnownHostsFile=/tmp/eidos_cm5_known_hosts
)

remote() {
  sshpass -p "${PASSWORD}" ssh "${SSH_OPTS[@]}" "${TARGET}" "$@"
}

remote_script() {
  sshpass -p "${PASSWORD}" ssh "${SSH_OPTS[@]}" "${TARGET}" 'bash -s' "$@"
}

copy_to_remote() {
  sshpass -p "${PASSWORD}" rsync -az --delete \
    -e "ssh ${SSH_OPTS[*]}" \
    "$@"
}

if [[ ! -d "${LOCAL_OPENCV_SRC}" ]]; then
  echo "OpenCV source not found: ${LOCAL_OPENCV_SRC}" >&2
  exit 1
fi

echo "==> Probing ${TARGET}"
remote_script "${WORK_ROOT}" <<'REMOTE'
set -euo pipefail
work_root="$1"
echo "host=$(hostname) arch=$(uname -m)"
test "$(uname -m)" = "aarch64"
mkdir -p "${work_root}"
REMOTE

echo "==> Installing build dependencies when package manager is available"
remote_script "${WORK_ROOT}" <<'REMOTE'
set -euo pipefail
work_root="$1"
if command -v apt-get >/dev/null 2>&1; then
  export DEBIAN_FRONTEND=noninteractive
  apt-get update
  apt-get install -y --no-install-recommends build-essential cmake pkg-config rsync ca-certificates
elif command -v dnf >/dev/null 2>&1; then
  dnf install -y gcc gcc-c++ cmake make pkgconf-pkg-config rsync ca-certificates
elif command -v apk >/dev/null 2>&1; then
  apk add --no-cache build-base cmake pkgconf rsync ca-certificates
fi
command -v cmake
command -v c++
mkdir -p "${work_root}"
REMOTE

echo "==> Copying OpenCV source to ${TARGET}:${WORK_ROOT}/opencv-4.13.0"
copy_to_remote \
  --exclude .git \
  --exclude build \
  "${LOCAL_OPENCV_SRC}/" "${TARGET}:${WORK_ROOT}/opencv-4.13.0/"

echo "==> Copying Eidos quick-compare test source"
remote "mkdir -p '${WORK_ROOT}/tests' '${WORK_ROOT}/reports'"
copy_to_remote \
  "${LOCAL_EIDOS_ROOT}/testing/opencv_quick_compare.cpp" \
  "${TARGET}:${WORK_ROOT}/tests/opencv_quick_compare.cpp"

echo "==> Configuring and building OpenCV 4.13.0 with NEON baseline"
remote_script "${WORK_ROOT}" <<'REMOTE'
set -euo pipefail
work_root="$1"
src="${work_root}/opencv-4.13.0"
build="${work_root}/opencv-build-neon"
install="${work_root}/opencv-install-neon"
jobs="$(nproc)"
cmake -S "${src}" -B "${build}" \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_INSTALL_PREFIX="${install}" \
  -DBUILD_LIST=core,imgproc \
  -DBUILD_SHARED_LIBS=ON \
  -DBUILD_TESTS=OFF \
  -DBUILD_PERF_TESTS=OFF \
  -DBUILD_EXAMPLES=OFF \
  -DBUILD_opencv_apps=OFF \
  -DBUILD_JAVA=OFF \
  -DBUILD_opencv_python2=OFF \
  -DBUILD_opencv_python3=OFF \
  -DWITH_IPP=OFF \
  -DWITH_OPENCL=OFF \
  -DWITH_TBB=OFF \
  -DENABLE_NEON=ON \
  -DCPU_BASELINE=NEON \
  -DCPU_BASELINE_REQUIRE=NEON \
  -DCPU_DISPATCH=
cmake --build "${build}" --parallel "${jobs}"
cmake --install "${build}"
grep -E "Baseline:|NEON|CPU/HW" "${build}/CMakeCache.txt" "${build}/CMakeVars.txt" 2>/dev/null || true
REMOTE

echo "==> Building OpenCV quick-compare test against installed NEON OpenCV"
remote_script "${WORK_ROOT}" <<'REMOTE'
set -euo pipefail
work_root="$1"
install="${work_root}/opencv-install-neon"
test_build="${work_root}/opencv-quick-compare-build"
mkdir -p "${test_build}"
c++ -O3 -DNDEBUG -std=c++17 \
  "${work_root}/tests/opencv_quick_compare.cpp" \
  -I"${install}/include/opencv4" \
  -L"${install}/lib" \
  -Wl,-rpath,"${install}/lib" \
  -lopencv_imgproc -lopencv_core \
  -o "${test_build}/opencv_quick_compare"
REMOTE

echo "==> Running OpenCV quick compare on CM5"
remote_script "${WORK_ROOT}" <<'REMOTE'
set -euo pipefail
work_root="$1"
export LD_LIBRARY_PATH="${work_root}/opencv-install-neon/lib:${LD_LIBRARY_PATH:-}"
"${work_root}/opencv-quick-compare-build/opencv_quick_compare" \
  1920 1080 30 gradient,random,sparse,dense,equal_rows,flat,camera_frame \
  | tee "${work_root}/reports/opencv_quick_compare_neon_1080p.md"
REMOTE

echo "==> Installed under ${WORK_ROOT}"
echo "    OpenCV install: ${WORK_ROOT}/opencv-install-neon"
echo "    Test binary:    ${WORK_ROOT}/opencv-quick-compare-build/opencv_quick_compare"
echo "    Report:         ${WORK_ROOT}/reports/opencv_quick_compare_neon_1080p.md"
