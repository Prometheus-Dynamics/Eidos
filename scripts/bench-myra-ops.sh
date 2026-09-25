#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
caller_dir="$PWD"

input="$repo_root/Myra.jpg"
output_dir=""
samples=20
warmup=3
min_sample_ms=100
max_batch=1048576
threads=1
features=""
implementations="eidos,image-rs"
operations=""
cxx="${CXX:-c++}"
native_cxx=1
skip_opencv=0
opencv_pkg="${OPENCV_PKG_CONFIG_NAME:-opencv4}"
opencv_pkg_config_path=""

usage() {
  cat <<'EOF'
Usage: scripts/bench-myra-ops.sh [options]

Build and run the Eidos/image-rs and OpenCV Myra operation benchmarks, then
write separate raw CSVs, a combined comment-free CSV, and provenance metadata.

  --input PATH              Input image (default: repository Myra.jpg)
  --output-dir PATH         Exact output directory (default: unique path under
                            $EIDOS_BENCH_OUTPUT_ROOT/eidos-bench, or /tmp/eidos-bench)
  --samples N               Independent samples per operation (default: 20)
  --warmup N                Same-instance untimed calls per operation (default: 3)
  --min-sample-ms MS        Minimum calibrated sample window (default: 100)
  --max-batch N             Calibration batch cap (default: 1048576)
  --threads N               OpenCV threads and RAYON_NUM_THREADS (default: 1)
  --features CSV            One Cargo feature set, e.g. x86,rayon (default: scalar)
  --implementations CSV     Rust implementations: eidos,image-rs (default: both)
  --operations CSV          Exact IDs passed to both runners; implementation-specific
                            IDs only select the implementation that provides them
  --cxx PATH                C++ compiler (default: $CXX or c++)
  --opencv-pkg NAME         pkg-config package for the OpenCV reference
                            (default: $OPENCV_PKG_CONFIG_NAME or opencv4)
  --opencv-pkg-config-path PATH
                            Prepend PATH while resolving the OpenCV package
  --no-native-cxx           Omit -march=native from the OpenCV runner build
  --skip-opencv             Run only selected Rust implementations; useful for
                            later profiles in a matrix after OpenCV ran once
  -h, --help                Show this help
EOF
}

need_value() {
  if (($# < 2)); then
    echo "error: $1 requires a value" >&2
    exit 2
  fi
}

while (($# > 0)); do
  case "$1" in
    --input)
      need_value "$@"
      input="$2"
      shift 2
      ;;
    --output-dir)
      need_value "$@"
      output_dir="$2"
      shift 2
      ;;
    --samples)
      need_value "$@"
      samples="$2"
      shift 2
      ;;
    --warmup)
      need_value "$@"
      warmup="$2"
      shift 2
      ;;
    --min-sample-ms)
      need_value "$@"
      min_sample_ms="$2"
      shift 2
      ;;
    --max-batch)
      need_value "$@"
      max_batch="$2"
      shift 2
      ;;
    --threads)
      need_value "$@"
      threads="$2"
      shift 2
      ;;
    --features)
      need_value "$@"
      features="$2"
      shift 2
      ;;
    --implementations)
      need_value "$@"
      implementations="$2"
      shift 2
      ;;
    --operations)
      need_value "$@"
      operations="$2"
      shift 2
      ;;
    --cxx)
      need_value "$@"
      cxx="$2"
      shift 2
      ;;
    --opencv-pkg)
      need_value "$@"
      opencv_pkg="$2"
      shift 2
      ;;
    --opencv-pkg-config-path)
      need_value "$@"
      opencv_pkg_config_path="$2"
      shift 2
      ;;
    --no-native-cxx)
      native_cxx=0
      shift
      ;;
    --skip-opencv)
      skip_opencv=1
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

if [[ -n "$opencv_pkg_config_path" ]]; then
  if [[ "$opencv_pkg_config_path" != /* ]]; then
    opencv_pkg_config_path="$caller_dir/$opencv_pkg_config_path"
  fi
  export PKG_CONFIG_PATH="$opencv_pkg_config_path${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi

if [[ "$features" == "scalar" || "$features" == "none" ]]; then
  features=""
fi

if [[ "$input" != /* ]]; then
  input="$caller_dir/$input"
fi
if [[ ! -f "$input" ]]; then
  echo "error: input image does not exist: $input" >&2
  exit 2
fi

feature_slug="${features:-scalar}"
feature_slug="${feature_slug//,/+}"
feature_slug="${feature_slug// /}"
feature_slug="$(LC_ALL=C tr -c 'A-Za-z0-9_+.-' '-' <<<"$feature_slug")"
feature_slug="${feature_slug%-}"
run_id="$(date -u +%Y%m%dT%H%M%SZ)-${feature_slug}-$$"
if [[ -z "$output_dir" ]]; then
  bench_output_root="${EIDOS_BENCH_OUTPUT_ROOT:-/tmp}"
  if [[ "$bench_output_root" != /* ]]; then
    bench_output_root="$caller_dir/$bench_output_root"
  fi
  output_dir="$bench_output_root/eidos-bench/myra-ops-bench/$run_id"
elif [[ "$output_dir" != /* ]]; then
  output_dir="$caller_dir/$output_dir"
fi

rust_csv="$output_dir/rust_samples.csv"
opencv_csv="$output_dir/opencv_samples.csv"
combined_csv="$output_dir/combined_samples.csv"
provenance="$output_dir/provenance.txt"
opencv_binary="$output_dir/bin/myra_ops_opencv"
canonical_rgb="$output_dir/canonical_rgb.ppm"
canonical_luma="$output_dir/canonical_luma.pgm"
mkdir -p "$output_dir/bin"

if ((!skip_opencv)); then
  if ! command -v pkg-config >/dev/null 2>&1; then
    echo "error: pkg-config is required unless --skip-opencv is used" >&2
    exit 1
  fi
  if ! pkg-config --exists "$opencv_pkg"; then
    echo "error: pkg-config could not find OpenCV package $opencv_pkg" >&2
    exit 1
  fi
  if ! command -v "$cxx" >/dev/null 2>&1; then
    echo "error: C++ compiler not found: $cxx" >&2
    exit 1
  fi
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo is required" >&2
  exit 1
fi

cxx_flags=(-std=c++17 -O3 -DNDEBUG -Wall -Wextra -Wpedantic)
if ((native_cxx)); then
  cxx_flags+=(-march=native)
fi
if [[ -n "${CXXFLAGS:-}" ]]; then
  read -r -a extra_cxx_flags <<<"$CXXFLAGS"
  cxx_flags+=("${extra_cxx_flags[@]}")
fi
cxx_command=()
if ((!skip_opencv)); then
  read -r -a opencv_flags <<<"$(pkg-config --cflags --libs "$opencv_pkg")"
  opencv_libdir="$(pkg-config --variable=libdir "$opencv_pkg")"
  if [[ -n "$opencv_libdir" ]]; then
    opencv_flags+=("-Wl,-rpath,$opencv_libdir")
  fi
  cxx_command=(
    "$cxx"
    "${cxx_flags[@]}"
    "$repo_root/tools/myra_ops_opencv.cpp"
    -o "$opencv_binary"
    "${opencv_flags[@]}"
  )
fi

common_args=(
  --input "$input"
  --samples "$samples"
  --warmup "$warmup"
  --min-sample-ms "$min_sample_ms"
  --max-batch "$max_batch"
)

rust_command=(
  cargo run
  --release
  --no-default-features
  -p eidos-benches
  --bin myra_ops_bench
)
if [[ -n "$features" ]]; then
  rust_command+=(--features "$features")
fi
rust_command+=(
  --
  "${common_args[@]}"
  --csv-out "$rust_csv"
  --implementations "$implementations"
  --canonical-rgb-out "$canonical_rgb"
  --canonical-luma-out "$canonical_luma"
)
if [[ -n "$operations" ]]; then
  rust_command+=(--operations "$operations")
fi

opencv_command=()
if ((!skip_opencv)); then
  opencv_command=(
    "$opencv_binary"
    "${common_args[@]}"
    --csv-out "$opencv_csv"
    --threads "$threads"
    --rgb-input "$canonical_rgb"
    --luma-input "$canonical_luma"
  )
  if [[ -n "$operations" ]]; then
    opencv_command+=(--operations "$operations")
  fi
fi

if ((!skip_opencv)); then
  echo "Compiling OpenCV runner with $opencv_pkg $(pkg-config --modversion "$opencv_pkg")" >&2
  "${cxx_command[@]}"
fi

echo "Running Rust benchmark (features=${features:-scalar}, threads=$threads)" >&2
(
  cd "$repo_root"
  RAYON_NUM_THREADS="$threads" "${rust_command[@]}"
)

if [[ ! -s "$canonical_rgb" || ! -s "$canonical_luma" ]]; then
  echo "error: Rust runner did not create the canonical RGB/luma sidecars" >&2
  exit 1
fi

if ((!skip_opencv)); then
  echo "Running OpenCV benchmark (threads=$threads)" >&2
  (
    cd "$repo_root"
    "${opencv_command[@]}"
  )
fi

csv_header="implementation,operation,sample,batch,elapsed_ns,ns_per_iter,mpix_per_s,input_width,input_height,output_width,output_height,checksum"
{
  echo "$csv_header"
  awk -v header="$csv_header" '!/^#/ && NF && $0 != header { print }' "$rust_csv"
  if ((!skip_opencv)); then
    awk -v header="$csv_header" '!/^#/ && NF && $0 != header { print }' "$opencv_csv"
  fi
} >"$combined_csv"

input_sha256="unknown"
if command -v sha256sum >/dev/null 2>&1; then
  input_sha256="$(sha256sum "$input" | awk '{print $1}')"
elif command -v shasum >/dev/null 2>&1; then
  input_sha256="$(shasum -a 256 "$input" | awk '{print $1}')"
fi

cpu_model="unknown"
if [[ -r /proc/cpuinfo ]]; then
  cpu_model="$(awk -F: '/^(model name|Model|Hardware)[[:space:]]*:/ { sub(/^[[:space:]]+/, "", $2); print $2; exit }' /proc/cpuinfo)"
  cpu_model="${cpu_model:-unknown}"
fi
git_commit="$(git -C "$repo_root" rev-parse HEAD 2>/dev/null || echo unknown)"
if [[ -n "$(git -C "$repo_root" status --porcelain 2>/dev/null)" ]]; then
  git_dirty=true
else
  git_dirty=false
fi
combined_rows="$(( $(wc -l <"$combined_csv") - 1 ))"

print_command() {
  local label="$1"
  shift
  printf '# %s=' "$label"
  printf '%q ' "$@"
  printf '\n'
}

{
  echo "# format=eidos-myra-ops-suite-provenance-v1"
  echo "# run_id=$run_id"
  echo "# script=scripts/bench-myra-ops.sh"
  echo "# input=$input"
  echo "# input_sha256=$input_sha256"
  echo "# canonical_rgb=$canonical_rgb"
  echo "# canonical_luma=$canonical_luma"
  echo "# output_dir=$output_dir"
  echo "# samples=$samples"
  echo "# warmup_iterations=$warmup"
  echo "# min_sample_ms=$min_sample_ms"
  echo "# max_batch=$max_batch"
  echo "# threads=$threads"
  echo "# cargo_features=${features:-scalar}"
  echo "# rust_implementations=$implementations"
  echo "# operations=${operations:-all}"
  echo "# opencv_skipped=$([[ $skip_opencv -eq 1 ]] && echo true || echo false)"
  if ((!skip_opencv)); then
    echo "# opencv_pkg=$opencv_pkg"
    echo "# opencv_pkg_config_path=${opencv_pkg_config_path:-inherited}"
    echo "# opencv_version=$(pkg-config --modversion "$opencv_pkg")"
    echo "# opencv_libdir=$(pkg-config --variable=libdir "$opencv_pkg")"
    echo "# cxx=$($cxx --version | sed -n '1p')"
  else
    echo "# opencv_version=not_run"
    echo "# cxx=not_used"
  fi
  echo "# rustc=$(rustc -Vv | tr '\n' ';')"
  echo "# cargo=$(cargo -V)"
  echo "# uname=$(uname -a)"
  echo "# cpu_model=$cpu_model"
  echo "# git_commit=$git_commit"
  echo "# git_dirty=$git_dirty"
  echo "# combined_rows=$combined_rows"
  if ((!skip_opencv)); then
    print_command cxx_command "${cxx_command[@]}"
  fi
  print_command rust_command "${rust_command[@]}"
  if ((!skip_opencv)); then
    print_command opencv_command "${opencv_command[@]}"
  fi
  echo
  echo "[rust_csv_provenance]"
  sed -n '/^#/p' "$rust_csv"
  echo
  if ((!skip_opencv)); then
    echo "[opencv_csv_provenance]"
    sed -n '/^#/p' "$opencv_csv"
  fi
} >"$provenance"

echo "Rust samples:     $rust_csv"
if ((!skip_opencv)); then
  echo "OpenCV samples:   $opencv_csv"
fi
echo "Combined samples: $combined_csv"
echo "Provenance:       $provenance"
