#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
usage: scripts/aarch64-fastedge-run.sh [options]

Build, upload, run, and archive aarch64 board fastedge detector timing cases.

Options:
  --case NAME:ENV...       Run only the provided case. May be repeated.
  --extra-case NAME:ENV... Add a case after the defaults. May be repeated.
  --preset NAME            Built-in case set: current, speed, legacy, none (default: current).
  --out DIR                Local archive root (default: metrics/aarch64-fastedge-runs).
  --host USER@HOST         board ssh target (default: $EIDOS_AARCH64_HOST, required).
  --pass PASS              sshpass password (default: root). Empty uses plain ssh.
  --remote-root DIR        aarch64 board corpus root containing manifest.csv.
  --remote-bin PATH        aarch64 board binary install path (default: /tmp/eidos_detect_image_current).
  --mask-dir DIR           Upload local masks and pass them to detector --mask-dir.
  --build-timeout DURATION Local timeout for the cross build command
                           (default: env EIDOS_AARCH64_BUILD_TIMEOUT or 20m).
  --remote-timeout DURATION
                           Local timeout for the aarch64 board detector run command
                           (default: env EIDOS_AARCH64_REMOTE_TIMEOUT or 15m).
  --baseline-csv PATH      Local detections_all.csv to compare every case against.
                           Use "none" to disable. If omitted, only cases in this
                           run are compared against the first case.
  --reference-fixture PATH Exact accepted-output fixture for every case.
                           Use "none" to disable (default: V651 local-78 fixture).
  --threads N              RAYON_NUM_THREADS for remote run (default: 2).
  --repeats N              Repeat each selected case N times in one upload/run (default: 1).
  --no-build               Skip cross build and upload the existing local binary.
  --no-upload              Skip binary upload.
  --allow-fail             Archive failed cases instead of returning a failing exit.
  --keep-remote            Do not delete the remote run directory after pulling results.
  --sheet                  Ask runner to write detections_sheet.png for each case.
  --stage-sheets           Ask runner to write input/mask/roi/quads/detections stage sheets.
  --write-overlays         Ask runner to write per-frame overlays for each case.
  --write-mask-images      Ask runner to write black/white CC-run mask images for each case.
  --sparse-gate-report     Ask runner to write sparse_gate_stats.csv and sparse_gate_summary.csv.
  --sparse-gate-images     Ask runner to write black/white sparse gate images.
  --candidate-features     Ask runner to write candidate_features.csv for filter analysis.
  --cell-features          Ask runner to write cell_features_8x8.csv for gate analysis.
  --component-features     Ask runner to write component_features.csv for root/filter analysis.
  --family-grid-report     Ask runner to write untimed per-detection family-grid evidence.
  --trace-profile          Save per-ROI compact trace profile CSVs for each case.
  -h, --help               Show this help.

Presets:
  current  Run the current baseline detector with its compiled/default env path.
  speed    Run current plus the current speed candidates we have been testing.
  legacy   Run the older broad ablation set.
  none     Run no defaults; useful with --case/--extra-case only.

Useful examples:
  scripts/aarch64-fastedge-run.sh
  scripts/aarch64-fastedge-run.sh --preset speed --sheet
  scripts/aarch64-fastedge-run.sh --preset speed --repeats 3
  scripts/aarch64-fastedge-run.sh --case base:
  scripts/aarch64-fastedge-run.sh --case 'roi_mode:FASTEDGE_LIVE_ROI_FRONTEND=countgrid-hyst'
  scripts/aarch64-fastedge-run.sh --case 'ab:FLAG_A=1,FLAG_B=0'

Every run is archived under metrics/aarch64-fastedge-runs/<run_id> with binary hashes,
source hashes, dataset hashes, archive hashes, git diffs, device info, remote logs,
timing CSVs, detection CSVs, and a rerun.sh file.
USAGE
}

original_args=("$@")
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

tmp_files=()
cleanup_tmp_files() {
  local tmp_file
  for tmp_file in "${tmp_files[@]}"; do
    [[ -n "$tmp_file" ]] && rm -f "$tmp_file" || true
  done
}
active_remote_dir=""
active_remote_dir_q=""
cleanup_remote_run() {
  [[ -n "${active_remote_dir:-}" ]] || return 0
  declare -p ssh_base >/dev/null 2>&1 || return 0
  [[ "${#ssh_base[@]}" -gt 0 ]] || return 0

  local remote_pattern remote_rm
  remote_pattern="${active_remote_dir//\//\\/}"
  remote_rm="${active_remote_dir_q:-$(printf '%q' "$active_remote_dir")}"
  timeout --foreground --kill-after=5s 10s "${ssh_base[@]}" "
    for p in \$(ps -eo pid,args | awk '/$remote_pattern/ && !/awk/ { print \$1 }'); do
      kill -TERM \$p 2>/dev/null || true
    done
    sleep 1
    for p in \$(ps -eo pid,args | awk '/$remote_pattern/ && !/awk/ { print \$1 }'); do
      kill -KILL \$p 2>/dev/null || true
    done
    rm -rf $remote_rm
  " >/dev/null 2>&1 || true
}
abort_cleanup() {
  trap - INT TERM
  cleanup_remote_run
  cleanup_tmp_files
  exit 130
}
trap cleanup_tmp_files EXIT
trap abort_cleanup INT TERM

aarch64_host="${EIDOS_AARCH64_HOST:-}"
aarch64_pass="${EIDOS_AARCH64_PASS:-root}"
aarch64_root="${EIDOS_AARCH64_ROOT:?set EIDOS_AARCH64_ROOT to the stills directory on the board}"
aarch64_bin="${EIDOS_AARCH64_BIN:-/tmp/eidos_detect_image_current}"
mask_dir="${EIDOS_AARCH64_MASK_DIR:-}"
aarch64_build_timeout="${EIDOS_AARCH64_BUILD_TIMEOUT:-20m}"
aarch64_remote_timeout="${EIDOS_AARCH64_REMOTE_TIMEOUT:-15m}"
aarch64_transfer_timeout="${EIDOS_AARCH64_TRANSFER_TIMEOUT:-5m}"
aarch64_ssh_connect_timeout="${EIDOS_AARCH64_SSH_CONNECT_TIMEOUT:-10}"
aarch64_ssh_alive_interval="${EIDOS_AARCH64_SSH_ALIVE_INTERVAL:-15}"
aarch64_ssh_alive_count="${EIDOS_AARCH64_SSH_ALIVE_COUNT:-3}"
baseline_csv="${EIDOS_AARCH64_BASELINE_CSV:-auto}"
reference_fixture="${EIDOS_AARCH64_REFERENCE_FIXTURE:-fixtures/benchmarks/v651-stills.json}"
out_root="${EIDOS_AARCH64_OUT_ROOT:-metrics/aarch64-fastedge-runs}"
target="${EIDOS_AARCH64_TARGET:-aarch64-unknown-linux-gnu}"
features="${EIDOS_AARCH64_FEATURES:-csv,neon,rayon}"
threads="${RAYON_NUM_THREADS:-2}"
preset="${EIDOS_AARCH64_PRESET:-current}"
repeats="${EIDOS_AARCH64_REPEATS:-1}"
rustflags="${RUSTFLAGS:--C target-cpu=cortex-a76}"
cargo_encoded_rustflags="${CARGO_ENCODED_RUSTFLAGS:-}"
build=1
upload=1
keep_remote=0
allow_fail=0
sheet=0
stage_sheets=0
write_overlays=0
write_mask_images=0
trace_profile=0
sparse_gate_report=0
sparse_gate_images=0
candidate_features=0
cell_features=0
component_features=0
family_grid_report=0

cases=()
extra_cases=()
custom_cases=0

speed_env_common="FASTEDGE_LIVE_FUSED_PRIMARY_VARIANTS=1,EIDOS_DETECTION_GUARDED_CORNER_SELECT=0,FASTEDGE_LIVE_APPEND_HULL_FROM_CURRENT=1,TRACE_COMPACT_HULL_ONLY=1,FASTEDGE_LIVE_DISABLE_VARIANT_EXTRA_DECODER=1,FASTEDGE_LIVE_TRACE_ROI_MIN_AREA=128"

preset_cases() {
  local name="$1"
  case "$name" in
    current)
      # Current means the 2026-07-01 baseline defaults baked into the binary:
      # base decode + selected sequential pregated failed-local decode only.
      printf '%s\n' "current:"
      ;;
    speed)
      printf '%s\n' \
        "current:" \
        "best_overlap_seqtrace:${speed_env_common},FASTEDGE_LIVE_TRACE_ROI_SPLIT_SIZE=192,FASTEDGE_LIVE_TRACE_ROI_SPLIT_PAD=0,FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=4,FASTEDGE_LIVE_PARALLEL_ROI_TRACE=0,FASTEDGE_LIVE_PARALLEL_QUAD_SOURCES=1" \
        "best_overlap_seqtrace_pregate:${speed_env_common},FASTEDGE_LIVE_TRACE_ROI_SPLIT_SIZE=192,FASTEDGE_LIVE_TRACE_ROI_SPLIT_PAD=0,FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=4,FASTEDGE_LIVE_PARALLEL_ROI_TRACE=0,FASTEDGE_LIVE_PARALLEL_QUAD_SOURCES=1,FASTEDGE_LIVE_BASE_EXTRA_PREGATE_MIN_DELTA=4,FASTEDGE_LIVE_BASE_EXTRA_PREGATE_MIN_RANGE=6" \
        "best_split192_cap4_parallel:${speed_env_common},FASTEDGE_LIVE_TRACE_ROI_SPLIT_SIZE=192,FASTEDGE_LIVE_TRACE_ROI_SPLIT_PAD=0,FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=4,FASTEDGE_LIVE_PARALLEL_ROI_TRACE=1" \
        "best_split192_cap4:${speed_env_common},FASTEDGE_LIVE_TRACE_ROI_SPLIT_SIZE=192,FASTEDGE_LIVE_TRACE_ROI_SPLIT_PAD=0,FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=4" \
        "fast_no_compact_trace:${speed_env_common},FASTEDGE_LIVE_TRACE_ROI_SPLIT_SIZE=256,FASTEDGE_LIVE_TRACE_ROI_SPLIT_PAD=0,FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=8,FASTEDGE_LIVE_DISABLE_COMPACT_TRACE=1" \
        "experimental_selective_trace:${speed_env_common},FASTEDGE_LIVE_TRACE_ROI_SPLIT_SIZE=256,FASTEDGE_LIVE_TRACE_ROI_SPLIT_PAD=0,FASTEDGE_LIVE_PRIMARY_MAX_VARIANTS=8,FASTEDGE_LIVE_SELECTIVE_COMPACT_TRACE=1,FASTEDGE_LIVE_SELECTIVE_TRACE_SKIP_COVER_X100=5"
      ;;
    legacy)
      printf '%s\n' \
        "base:" \
        "split2_o128:FASTEDGE_LIVE_PARALLEL_ROI_TRACE=1,FASTEDGE_LIVE_PARALLEL_TRACE_SPLITS=2,FASTEDGE_LIVE_PARALLEL_TRACE_OVERLAP=128" \
        "no_guarded:EIDOS_DETECTION_GUARDED_CORNER_SELECT=0" \
        "no_edge_no_guarded:EIDOS_DETECTION_EDGE_REFINE=0,EIDOS_DETECTION_GUARDED_CORNER_SELECT=0" \
        "no_hull:FASTEDGE_APPEND_COMPONENT_HULL_DP_QUADS=0" \
        "no_boundary:FASTEDGE_APPEND_COMPONENT_BOUNDARY_EXTREMA_QUADS=0" \
        "no_hull_boundary:FASTEDGE_APPEND_COMPONENT_HULL_DP_QUADS=0,FASTEDGE_APPEND_COMPONENT_BOUNDARY_EXTREMA_QUADS=0"
      ;;
    none)
      ;;
    *)
      echo "unknown preset: $name" >&2
      echo "valid presets: current, speed, legacy, none" >&2
      exit 2
      ;;
  esac
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --case)
      [[ $# -ge 2 ]] || { echo "missing value for --case" >&2; exit 2; }
      if [[ "$custom_cases" -eq 0 ]]; then
        cases=()
        custom_cases=1
      fi
      cases+=("$2")
      shift 2
      ;;
    --extra-case)
      [[ $# -ge 2 ]] || { echo "missing value for --extra-case" >&2; exit 2; }
      extra_cases+=("$2")
      shift 2
      ;;
    --preset)
      [[ $# -ge 2 ]] || { echo "missing value for --preset" >&2; exit 2; }
      preset="$2"
      shift 2
      ;;
    --out)
      [[ $# -ge 2 ]] || { echo "missing value for --out" >&2; exit 2; }
      out_root="$2"
      shift 2
      ;;
    --host)
      [[ $# -ge 2 ]] || { echo "missing value for --host" >&2; exit 2; }
      aarch64_host="$2"
      shift 2
      ;;
    --pass)
      [[ $# -ge 2 ]] || { echo "missing value for --pass" >&2; exit 2; }
      aarch64_pass="$2"
      shift 2
      ;;
    --remote-root)
      [[ $# -ge 2 ]] || { echo "missing value for --remote-root" >&2; exit 2; }
      aarch64_root="$2"
      shift 2
      ;;
    --remote-bin)
      [[ $# -ge 2 ]] || { echo "missing value for --remote-bin" >&2; exit 2; }
      aarch64_bin="$2"
      shift 2
      ;;
    --mask-dir)
      [[ $# -ge 2 ]] || { echo "missing value for --mask-dir" >&2; exit 2; }
      mask_dir="$2"
      shift 2
      ;;
    --build-timeout)
      [[ $# -ge 2 ]] || { echo "missing value for --build-timeout" >&2; exit 2; }
      aarch64_build_timeout="$2"
      shift 2
      ;;
    --remote-timeout)
      [[ $# -ge 2 ]] || { echo "missing value for --remote-timeout" >&2; exit 2; }
      aarch64_remote_timeout="$2"
      shift 2
      ;;
    --baseline-csv)
      [[ $# -ge 2 ]] || { echo "missing value for --baseline-csv" >&2; exit 2; }
      baseline_csv="$2"
      shift 2
      ;;
    --reference-fixture)
      [[ $# -ge 2 ]] || { echo "missing value for --reference-fixture" >&2; exit 2; }
      reference_fixture="$2"
      shift 2
      ;;
    --threads)
      [[ $# -ge 2 ]] || { echo "missing value for --threads" >&2; exit 2; }
      threads="$2"
      shift 2
      ;;
    --repeats)
      [[ $# -ge 2 ]] || { echo "missing value for --repeats" >&2; exit 2; }
      repeats="$2"
      shift 2
      ;;
    --no-build)
      build=0
      shift
      ;;
    --no-upload)
      upload=0
      shift
      ;;
    --allow-fail)
      allow_fail=1
      shift
      ;;
    --keep-remote)
      keep_remote=1
      shift
      ;;
    --sheet)
      sheet=1
      shift
      ;;
    --stage-sheets)
      stage_sheets=1
      shift
      ;;
    --write-overlays)
      write_overlays=1
      shift
      ;;
    --write-mask-images)
      write_mask_images=1
      shift
      ;;
    --sparse-gate-report)
      sparse_gate_report=1
      shift
      ;;
    --sparse-gate-images)
      sparse_gate_report=1
      sparse_gate_images=1
      shift
      ;;
    --candidate-features)
      candidate_features=1
      shift
      ;;
    --cell-features)
      cell_features=1
      shift
      ;;
    --component-features)
      component_features=1
      shift
      ;;
    --family-grid-report)
      family_grid_report=1
      shift
      ;;
    --trace-profile)
      trace_profile=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [[ "${#cases[@]}" -eq 0 ]]; then
  mapfile -t cases < <(preset_cases "$preset")
fi
cases+=("${extra_cases[@]}")

if [[ "$baseline_csv" == "auto" ]]; then
  baseline_csv=""
elif [[ "$baseline_csv" == "none" ]]; then
  baseline_csv=""
fi

if [[ "${#cases[@]}" -eq 0 ]]; then
  echo "no cases selected; use --preset current, --preset speed, or at least one --case" >&2
  exit 2
fi
if [[ ! "$repeats" =~ ^[1-9][0-9]*$ ]]; then
  echo "--repeats must be a positive integer, got: $repeats" >&2
  exit 2
fi
if [[ "$repeats" -gt 1 ]]; then
  repeated_cases=()
  for spec in "${cases[@]}"; do
    name="${spec%%:*}"
    envs=""
    if [[ "$spec" == *:* ]]; then
      envs="${spec#*:}"
    fi
    for ((repeat_index = 1; repeat_index <= repeats; repeat_index++)); do
      repeated_cases+=("$(printf '%s_r%02d:%s' "$name" "$repeat_index" "$envs")")
    done
  done
  cases=("${repeated_cases[@]}")
fi
if [[ -n "$baseline_csv" && ! -f "$baseline_csv" ]]; then
  echo "baseline CSV does not exist: $baseline_csv" >&2
  exit 2
fi
if [[ "$reference_fixture" == "none" ]]; then
  reference_fixture=""
elif [[ -n "$reference_fixture" && ! -f "$reference_fixture" ]]; then
  echo "reference fixture does not exist: $reference_fixture" >&2
  exit 2
fi
if [[ -n "$mask_dir" && ! -d "$mask_dir" ]]; then
  echo "mask dir does not exist: $mask_dir" >&2
  exit 2
fi

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "missing required command: $1" >&2
    exit 127
  }
}

need_cmd awk
need_cmd date
need_cmd git
need_cmd mktemp
need_cmd sha256sum
need_cmd sort
need_cmd scp
need_cmd ssh
need_cmd tar
need_cmd timeout
if [[ "$build" -eq 1 ]]; then
  need_cmd cross
fi
if [[ -n "$aarch64_pass" ]]; then
  need_cmd sshpass
fi

ssh_opts=(
  -o StrictHostKeyChecking=no
  -o UserKnownHostsFile=/dev/null
  -o LogLevel=ERROR
  -o ConnectTimeout="$aarch64_ssh_connect_timeout"
  -o ServerAliveInterval="$aarch64_ssh_alive_interval"
  -o ServerAliveCountMax="$aarch64_ssh_alive_count"
)
[[ -n "${aarch64_host}" ]] || { echo "error: no board: pass --host USER@HOST or set EIDOS_AARCH64_HOST" >&2; exit 2; }
ssh_base=(ssh "${ssh_opts[@]}" "$aarch64_host")
scp_base=(scp -O "${ssh_opts[@]}")
if [[ -n "$aarch64_pass" ]]; then
  ssh_base=(sshpass -p "$aarch64_pass" ssh "${ssh_opts[@]}" "$aarch64_host")
  scp_base=(sshpass -p "$aarch64_pass" scp -O "${ssh_opts[@]}")
fi

ssh_transfer() {
  timeout --foreground --kill-after=10s "$aarch64_transfer_timeout" "${ssh_base[@]}" "$@"
}

ssh_remote_run() {
  timeout --foreground --kill-after=10s "$aarch64_remote_timeout" "${ssh_base[@]}" "$@"
}

target_dir="${CARGO_TARGET_DIR:-target}"
bin_path="$target_dir/$target/release/eidos_detect_image"
build_log_tmp="$(mktemp)"
tmp_files+=("$build_log_tmp")

if [[ "$build" -eq 1 ]]; then
  {
    build_env=()
    if [[ -n "$rustflags" ]]; then
      build_env+=("RUSTFLAGS=$rustflags")
    fi
    if [[ -n "$cargo_encoded_rustflags" ]]; then
      build_env+=("CARGO_ENCODED_RUSTFLAGS=$cargo_encoded_rustflags")
    fi
    printf 'command='
    if [[ -n "$rustflags" ]]; then
      printf 'RUSTFLAGS=%q ' "$rustflags"
    fi
    if [[ -n "$cargo_encoded_rustflags" ]]; then
      printf 'CARGO_ENCODED_RUSTFLAGS=%q ' "$cargo_encoded_rustflags"
    fi
    printf '%q ' timeout --foreground --kill-after=10s "$aarch64_build_timeout" cross build -p eidos-examples --bin eidos_detect_image --release --target "$target" --features "$features"
    echo
    if [[ "${#build_env[@]}" -gt 0 ]]; then
      timeout --foreground --kill-after=10s "$aarch64_build_timeout" env "${build_env[@]}" cross build -p eidos-examples --bin eidos_detect_image --release --target "$target" --features "$features"
    else
      timeout --foreground --kill-after=10s "$aarch64_build_timeout" cross build -p eidos-examples --bin eidos_detect_image --release --target "$target" --features "$features"
    fi
  } 2>&1 | tee "$build_log_tmp"
else
  {
    echo "build skipped by --no-build"
    echo "expected_binary=$bin_path"
  } > "$build_log_tmp"
fi

if [[ ! -x "$bin_path" ]]; then
  echo "missing built binary: $bin_path" >&2
  exit 1
fi

git_head="$(git rev-parse HEAD 2>/dev/null || echo unknown)"
git_short="${git_head:0:12}"
bin_sha="$(sha256sum "$bin_path" | awk '{print $1}')"
bin_short="${bin_sha:0:12}"
stamp="$(date -u +%Y%m%dT%H%M%SZ)"

source_list_raw_tmp="$(mktemp)"
source_list_tmp="$(mktemp)"
source_manifest_tmp="$(mktemp)"
tmp_files+=("$source_list_raw_tmp" "$source_list_tmp" "$source_manifest_tmp")
git ls-files -z --cached --others --exclude-standard \
  Cargo.toml Cargo.lock crates examples scripts tools \
  | sort -z > "$source_list_raw_tmp"
while IFS= read -r -d '' source_file; do
  [[ -f "$source_file" ]] && printf '%s\0' "$source_file"
done < "$source_list_raw_tmp" > "$source_list_tmp"
while IFS= read -r -d '' source_file; do
      [[ -f "$source_file" ]] && sha256sum "$source_file"
done < "$source_list_tmp" > "$source_manifest_tmp"
source_tree_sha="$(sha256sum "$source_manifest_tmp" | awk '{print $1}')"
source_short="${source_tree_sha:0:12}"

run_id="${stamp}_${git_short}_${source_short}_${bin_short}"
local_dir="$out_root/$run_id"
remote_dir="/tmp/eidos_aarch64_fastedge_${run_id}"
active_remote_dir="$remote_dir"
active_remote_dir_q="$(printf '%q' "$remote_dir")"
mkdir -p "$local_dir"
ln -sfn "$run_id" "$out_root/latest"
mv "$source_manifest_tmp" "$local_dir/source_files.sha256"
mv "$build_log_tmp" "$local_dir/build.log"
tmp_files=("${tmp_files[@]/$source_manifest_tmp}")
tmp_files=("${tmp_files[@]/$build_log_tmp}")
printf '%s  source_files.sha256\n' "$source_tree_sha" > "$local_dir/source_tree.sha256"
tr '\0' '\n' < "$source_list_tmp" > "$local_dir/source_files.txt"
tar --null -czf "$local_dir/source_snapshot.tar.gz" -T "$source_list_tmp"
rm -f "$source_list_raw_tmp" "$source_list_tmp"
tmp_files=("${tmp_files[@]/$source_list_raw_tmp}")
tmp_files=("${tmp_files[@]/$source_list_tmp}")
git diff --binary > "$local_dir/git_diff_worktree.patch" || true
git diff --cached --binary > "$local_dir/git_diff_cached.patch" || true
git ls-files --others --exclude-standard > "$local_dir/git_untracked_files.txt" || true
git show --no-patch --format=fuller HEAD > "$local_dir/git_head.txt" 2>/dev/null || true

cases_tsv="$local_dir/cases.tsv"
: > "$cases_tsv"
for spec in "${cases[@]}"; do
  name="${spec%%:*}"
  envs=""
  if [[ "$spec" == *:* ]]; then
    envs="${spec#*:}"
  fi
  if [[ -z "$name" || "$name" == "$spec" && "$spec" != *:* ]]; then
    echo "case must be NAME:ENV..., got: $spec" >&2
    exit 2
  fi
  if [[ ! "$name" =~ ^[A-Za-z0-9_.-]+$ ]]; then
    echo "case name must be filesystem-safe, got: $name" >&2
    exit 2
  fi
  if [[ "$envs" =~ [[:space:]] ]]; then
    echo "case env overrides must be comma-separated with no whitespace, got: $spec" >&2
    exit 2
  fi
  printf '%s\t%s\n' "$name" "$envs" >> "$cases_tsv"
done

{
  echo "run_id=$run_id"
  echo "utc=$stamp"
  echo "repo_root=$repo_root"
  echo "git_head=$git_head"
  echo "source_tree_sha256=$source_tree_sha"
  echo "git_dirty_count=$(git status --short | wc -l | tr -d ' ')"
  echo "target=$target"
  echo "features=$features"
  echo "RUSTFLAGS=$rustflags"
  echo "CARGO_ENCODED_RUSTFLAGS=$cargo_encoded_rustflags"
  echo "preset=$preset"
  printf 'argv='
  printf '%q ' "${original_args[@]}"
  echo
  echo "bin_path=$bin_path"
  echo "bin_sha256=$bin_sha"
  echo "source_tree_sha256=$source_tree_sha"
  echo "bin_size_bytes=$(wc -c < "$bin_path" | tr -d ' ')"
  echo "aarch64_host=$aarch64_host"
  echo "aarch64_root=$aarch64_root"
  echo "aarch64_bin=$aarch64_bin"
  echo "mask_dir=$mask_dir"
  echo "aarch64_build_timeout=$aarch64_build_timeout"
  echo "aarch64_remote_timeout=$aarch64_remote_timeout"
  echo "aarch64_transfer_timeout=$aarch64_transfer_timeout"
  echo "aarch64_ssh_connect_timeout=$aarch64_ssh_connect_timeout"
  echo "aarch64_ssh_alive_interval=$aarch64_ssh_alive_interval"
  echo "aarch64_ssh_alive_count=$aarch64_ssh_alive_count"
  echo "baseline_csv=$baseline_csv"
  echo "remote_dir=$remote_dir"
  echo "threads=$threads"
  echo "repeats=$repeats"
  echo "case_count=${#cases[@]}"
  echo "allow_fail=$allow_fail"
  echo "sheet=$sheet"
  echo "stage_sheets=$stage_sheets"
  echo "write_overlays=$write_overlays"
  echo "write_mask_images=$write_mask_images"
  echo "trace_profile=$trace_profile"
  echo "sparse_gate_report=$sparse_gate_report"
  echo "sparse_gate_images=$sparse_gate_images"
  echo "candidate_features=$candidate_features"
  echo "cell_features=$cell_features"
  echo "component_features=$component_features"
  echo "family_grid_report=$family_grid_report"
  echo
  echo "[binary_file]"
  file "$bin_path" 2>/dev/null || true
  echo
  echo "[tool_versions]"
  rustc --version 2>/dev/null || true
  cargo --version 2>/dev/null || true
  cross --version 2>/dev/null || true
  echo
  echo "[git_status_short]"
  git status --short
  echo
  echo "[git_diff_stat]"
  git diff --stat
} > "$local_dir/run_info.txt"

printf '%s  %s\n' "$bin_sha" "$bin_path" > "$local_dir/binary.sha256"
cp "$bin_path" "$local_dir/eidos_detect_image"
chmod +x "$local_dir/eidos_detect_image"
sha256sum "$local_dir/eidos_detect_image" > "$local_dir/archived_binary.sha256"
{
  echo "path=$bin_path"
  echo "archived_path=$local_dir/eidos_detect_image"
  echo "sha256=$bin_sha"
  echo "size_bytes=$(wc -c < "$bin_path" | tr -d ' ')"
  echo "target=$target"
  echo "features=$features"
  echo "RUSTFLAGS=$rustflags"
  echo "CARGO_ENCODED_RUSTFLAGS=$cargo_encoded_rustflags"
  file "$bin_path" 2>/dev/null || true
} > "$local_dir/binary_info.txt"

{
  echo "{"
  printf '  "run_id": "%s",\n' "$run_id"
  printf '  "utc": "%s",\n' "$stamp"
  printf '  "git_head": "%s",\n' "$git_head"
  printf '  "source_tree_sha256": "%s",\n' "$source_tree_sha"
  printf '  "binary_sha256": "%s",\n' "$bin_sha"
  printf '  "target": "%s",\n' "$target"
  printf '  "features": "%s",\n' "$features"
  printf '  "rustflags": "%s",\n' "$rustflags"
  printf '  "cargo_encoded_rustflags": "%s",\n' "$cargo_encoded_rustflags"
  printf '  "aarch64_host": "%s",\n' "$aarch64_host"
  printf '  "aarch64_root": "%s",\n' "$aarch64_root"
  printf '  "aarch64_bin": "%s",\n' "$aarch64_bin"
  printf '  "mask_dir": "%s",\n' "$mask_dir"
  printf '  "aarch64_build_timeout": "%s",\n' "$aarch64_build_timeout"
  printf '  "aarch64_remote_timeout": "%s",\n' "$aarch64_remote_timeout"
  printf '  "aarch64_transfer_timeout": "%s",\n' "$aarch64_transfer_timeout"
  printf '  "baseline_csv": "%s",\n' "$baseline_csv"
  printf '  "threads": "%s",\n' "$threads"
  printf '  "repeats": "%s",\n' "$repeats"
  printf '  "preset": "%s",\n' "$preset"
  printf '  "allow_fail": %s,\n' "$([[ "$allow_fail" -eq 1 ]] && echo true || echo false)"
  printf '  "sheet": %s,\n' "$([[ "$sheet" -eq 1 ]] && echo true || echo false)"
  printf '  "stage_sheets": %s,\n' "$([[ "$stage_sheets" -eq 1 ]] && echo true || echo false)"
  printf '  "write_overlays": %s,\n' "$([[ "$write_overlays" -eq 1 ]] && echo true || echo false)"
  printf '  "write_mask_images": %s,\n' "$([[ "$write_mask_images" -eq 1 ]] && echo true || echo false)"
  printf '  "trace_profile": %s,\n' "$([[ "$trace_profile" -eq 1 ]] && echo true || echo false)"
  printf '  "sparse_gate_report": %s,\n' "$([[ "$sparse_gate_report" -eq 1 ]] && echo true || echo false)"
  printf '  "sparse_gate_images": %s,\n' "$([[ "$sparse_gate_images" -eq 1 ]] && echo true || echo false)"
  printf '  "candidate_features": %s,\n' "$([[ "$candidate_features" -eq 1 ]] && echo true || echo false)"
  printf '  "cell_features": %s,\n' "$([[ "$cell_features" -eq 1 ]] && echo true || echo false)"
  printf '  "component_features": %s,\n' "$([[ "$component_features" -eq 1 ]] && echo true || echo false)"
  printf '  "family_grid_report": %s\n' "$([[ "$family_grid_report" -eq 1 ]] && echo true || echo false)"
  echo "}"
} > "$local_dir/provenance.json"

{
  echo "aarch64 board fastedge test run"
  echo
  echo "run_id: $run_id"
  echo "git_head: $git_head"
  echo "source_tree_sha256: $source_tree_sha"
  echo "binary_sha256: $bin_sha"
  echo "target: $target"
  echo "features: $features"
  echo "RUSTFLAGS: $rustflags"
  echo "CARGO_ENCODED_RUSTFLAGS: $cargo_encoded_rustflags"
  echo "aarch64_host: $aarch64_host"
  echo "aarch64_root: $aarch64_root"
  echo "mask_dir: $mask_dir"
  echo "aarch64_build_timeout: $aarch64_build_timeout"
  echo "aarch64_remote_timeout: $aarch64_remote_timeout"
  echo "aarch64_transfer_timeout: $aarch64_transfer_timeout"
  echo "rayon_threads: $threads"
  echo "repeats: $repeats"
  echo "preset: $preset"
  echo "case_count: ${#cases[@]}"
  echo "allow_fail: $allow_fail"
  echo "sparse_gate_report: $sparse_gate_report"
  echo "sparse_gate_images: $sparse_gate_images"
  echo
  echo "Important files:"
  echo "  build.log                    local cross build command and output"
  echo "  overview.csv                 one-line p95/max summary per case"
  echo "  SUMMARY.txt                  human-readable run summary and diff status"
  echo "  cases.tsv                    exact case names and env overrides"
  echo "  run_info.txt                 local git/build metadata"
  echo "  binary_info.txt              local binary file metadata"
  echo "  binary.sha256                local binary hash"
  echo "  archived_binary.sha256       hash of archived runnable binary copy"
  echo "  eidos_detect_image           exact local binary that was uploaded and timed"
  echo "  provenance.json              machine-readable run/build/device inputs"
  echo "  remote_binary.sha256         remote binary hash that must match local before timing"
  echo "  source_tree.sha256           hash of source_files.sha256"
  echo "  source_files.sha256          per-file hash of Cargo/crates/examples/scripts inputs"
  echo "  source_files.txt             source files included in source hash/snapshot"
  echo "  source_snapshot.tar.gz       reproducible snapshot of the hashed source inputs"
  echo "  archive_files.sha256         per-file hash of every saved artifact in this run"
  echo "  archive_tree.sha256          hash of archive_files.sha256"
  echo "  git_diff_worktree.patch      unstaged tracked-file diff at run time"
  echo "  git_diff_cached.patch        staged tracked-file diff at run time"
  echo "  git_untracked_files.txt      untracked files present at run time"
  echo "  git_head.txt                 HEAD commit metadata"
  echo "  remote/device_info.txt       aarch64 board host, CPU, disk, and remote binary metadata"
  echo "  remote/dataset_info.txt      aarch64 board manifest/input image count and hashes"
  echo "  remote/dataset_files.sha256  sha256 list for manifest.csv and input images"
  echo "  remote/stage_summary.csv     all case timing_stats.csv rows prefixed with case"
  echo "  remote/results/<case>/case_info.txt exact remote command/env for the case"
  echo "  remote/results/<case>/       per-case summary.csv, timing_stats.csv, detections"
  echo "  remote/results/<case>/stage_sheets/ per-frame stage rows when --stage-sheets is used"
  echo "  remote/results/<case>/stage_sheets_all.png combined stage sheet when --stage-sheets is used"
  echo "  remote/results/<case>/sparse_gate_stats.csv per-frame sparse gate work/coverage metrics when --sparse-gate-report is used"
  echo "  remote/results/<case>/sparse_gate_summary.csv aggregate sparse gate metrics when --sparse-gate-report is used"
  echo "  remote/results/<case>/trace_profile.csv per-ROI trace profile when --trace-profile is used"
  echo "  remote/logs/<case>.log       full remote stdout/stderr for each case"
  echo "  detection_set_compare/       exact label,id set diff and full row diff against the first case"
  echo "  baseline_compare/            exact label,id set diff and full row diff against --baseline-csv"
  echo "  rerun.sh                     reproduces this runner invocation"
} > "$local_dir/MANIFEST.txt"

{
  echo "#!/usr/bin/env bash"
  echo "set -euo pipefail"
  printf 'cd %q\n' "$repo_root"
  printf 'EIDOS_AARCH64_HOST=%q EIDOS_AARCH64_ROOT=%q EIDOS_AARCH64_BIN=%q EIDOS_AARCH64_BUILD_TIMEOUT=%q EIDOS_AARCH64_REMOTE_TIMEOUT=%q EIDOS_AARCH64_TRANSFER_TIMEOUT=%q EIDOS_AARCH64_TARGET=%q EIDOS_AARCH64_FEATURES=%q EIDOS_AARCH64_BASELINE_CSV=%q RAYON_NUM_THREADS=%q RUSTFLAGS=%q CARGO_ENCODED_RUSTFLAGS=%q %q' \
    "$aarch64_host" "$aarch64_root" "$aarch64_bin" "$aarch64_build_timeout" "$aarch64_remote_timeout" "$aarch64_transfer_timeout" "$target" "$features" "$baseline_csv" "$threads" "$rustflags" "$cargo_encoded_rustflags" "scripts/aarch64-fastedge-run.sh"
  for arg in "${original_args[@]}"; do
    printf ' %q' "$arg"
  done
  echo
} > "$local_dir/rerun.sh"
chmod +x "$local_dir/rerun.sh"

echo "run_dir=$local_dir"
echo "bin_sha256=$bin_sha"

remote_bin_q="$(printf '%q' "$aarch64_bin")"
remote_dir_q="$(printf '%q' "$remote_dir")"
remote_root_q="$(printf '%q' "$aarch64_root")"

ssh_transfer "rm -rf $remote_dir_q && mkdir -p $remote_dir_q/results $remote_dir_q/logs"
ssh_transfer "cat > $remote_dir_q/cases.tsv" < "$cases_tsv"

if [[ -n "$mask_dir" ]]; then
  remote_mask_dir="$remote_dir/masks"
  remote_mask_dir_q="$(printf '%q' "$remote_mask_dir")"
  ssh_transfer "mkdir -p $remote_mask_dir_q"
  tar -C "$mask_dir" -cf - . | ssh_transfer "tar -C $remote_mask_dir_q -xf -"
else
  remote_mask_dir=""
fi

if [[ "$upload" -eq 1 ]]; then
  timeout --foreground --kill-after=10s "$aarch64_transfer_timeout" \
    "${scp_base[@]}" "$bin_path" "$aarch64_host:${aarch64_bin}.new"
  ssh_transfer "chmod +x ${remote_bin_q}.new && mv ${remote_bin_q}.new $remote_bin_q"
fi

remote_bin_sha="$(ssh_transfer "sha256sum $remote_bin_q" | awk '{print $1}')"
printf '%s  %s\n' "$remote_bin_sha" "$aarch64_host:$aarch64_bin" > "$local_dir/remote_binary.sha256"
if [[ "$remote_bin_sha" != "$bin_sha" ]]; then
  {
    echo "remote binary hash mismatch"
    echo "local:  $bin_sha  $bin_path"
    echo "remote: $remote_bin_sha  $aarch64_host:$aarch64_bin"
    echo "Refusing to run because timing would not correspond to this build."
  } >&2
  exit 1
fi

runner_flags=()
if [[ "$sheet" -eq 1 ]]; then
  runner_flags+=(--sheet)
fi
if [[ "$stage_sheets" -eq 1 ]]; then
  runner_flags+=(--stage-sheets)
fi
if [[ "$write_overlays" -eq 1 ]]; then
  runner_flags+=(--write-overlays)
fi
if [[ "$write_mask_images" -eq 1 ]]; then
  runner_flags+=(--write-mask-images)
fi
if [[ "$sparse_gate_report" -eq 1 ]]; then
  runner_flags+=(--sparse-gate-report)
fi
if [[ "$sparse_gate_images" -eq 1 ]]; then
  runner_flags+=(--sparse-gate-images)
fi
if [[ "$candidate_features" -eq 1 ]]; then
  runner_flags+=(--candidate-features)
fi
if [[ "$cell_features" -eq 1 ]]; then
  runner_flags+=(--cell-features)
fi
if [[ "$component_features" -eq 1 ]]; then
  runner_flags+=(--component-features)
fi
if [[ "$family_grid_report" -eq 1 ]]; then
  runner_flags+=(--family-grid-report)
fi
if [[ -n "$remote_mask_dir" ]]; then
  runner_flags+=(--mask-dir "$remote_mask_dir")
fi

remote_script="$local_dir/remote_run.sh"
cat > "$remote_script" <<'REMOTE_SCRIPT'
#!/usr/bin/env bash
set -euo pipefail

remote_dir="$1"
aarch64_root="$2"
aarch64_bin="$3"
threads="$4"
trace_profile="$5"
shift 5
runner_flags=("$@")

if [[ ! -x "$aarch64_bin" ]]; then
  echo "remote binary is missing or not executable: $aarch64_bin" >&2
  exit 1
fi
if [[ ! -f "$aarch64_root/manifest.csv" ]]; then
  echo "remote manifest is missing: $aarch64_root/manifest.csv" >&2
  exit 1
fi

{
  echo "utc=$(date -u +%Y%m%dT%H%M%SZ)"
  echo "hostname=$(hostname 2>/dev/null || true)"
  echo "uname=$(uname -a 2>/dev/null || true)"
  echo "arch=$(uname -m 2>/dev/null || true)"
  echo "aarch64_root=$aarch64_root"
  echo "aarch64_bin=$aarch64_bin"
  echo "threads=$threads"
  echo
  echo "[df]"
  df -h / /tmp 2>/dev/null || true
  echo
  echo "[binary]"
  sha256sum "$aarch64_bin" 2>/dev/null || true
  ls -l "$aarch64_bin" 2>/dev/null || true
  command -v file >/dev/null 2>&1 && file "$aarch64_bin" || true
  echo
  echo "[cpu]"
  command -v lscpu >/dev/null 2>&1 && lscpu || sed -n '1,120p' /proc/cpuinfo 2>/dev/null || true
} > "$remote_dir/device_info.txt"

{
  echo "aarch64_root=$aarch64_root"
  echo "manifest=$aarch64_root/manifest.csv"
  echo "manifest_sha256=$(sha256sum "$aarch64_root/manifest.csv" 2>/dev/null | awk '{print $1}')"
  echo "manifest_rows=$(awk 'END { print NR + 0 }' "$aarch64_root/manifest.csv" 2>/dev/null)"
  echo "input_file_count=$(find "$aarch64_root" -maxdepth 1 -type f \
    \( -name 'manifest.csv' -o -name '*.png' -o -name '*.jpg' -o -name '*.jpeg' -o -name '*.bmp' -o -name '*.pgm' -o -name '*.ppm' \) \
    | wc -l | tr -d ' ')"
} > "$remote_dir/dataset_info.txt"

find "$aarch64_root" -maxdepth 1 -type f \
  \( -name 'manifest.csv' -o -name '*.png' -o -name '*.jpg' -o -name '*.jpeg' -o -name '*.bmp' -o -name '*.pgm' -o -name '*.ppm' \) \
  -print0 \
  | sort -z \
  | xargs -0 sha256sum > "$remote_dir/dataset_files.sha256"

overview="$remote_dir/remote_overview.csv"
stage_summary="$remote_dir/stage_summary.csv"
echo "case,status,detections,trace_roi_avg,trace_roi_max,detect_avg_ms,detect_p50_ms,detect_p90_ms,detect_p95_ms,detect_p99_ms,detect_max_ms,internal_p95_ms,mask_p95_ms,roi_p95_ms,trace_p95_ms,hull_p95_ms,boundary_p95_ms,decode_p95_ms,post_p95_ms" > "$overview"
echo "case,stage,avg_ms,p50_ms,p90_ms,p95_ms,p99_ms,max_ms" > "$stage_summary"

stage_stat() {
  local file="$1"
  local stage="$2"
  local col="$3"
  awk -F, -v stage="$stage" -v col="$col" '$1 == stage { print $col }' "$file"
}

while IFS=$'\t' read -r name envs; do
  [[ -n "$name" ]] || continue
  out="$remote_dir/results/$name"
  log="$remote_dir/logs/$name.log"
  rm -rf "$out"
  mkdir -p "$out"
  echo "running case=$name env=$envs"
  env_args=()
  if [[ -n "${envs:-}" ]]; then
    IFS=',' read -r -a env_args <<< "$envs"
  fi
  if [[ "$trace_profile" -eq 1 ]]; then
    env_args+=("FASTEDGE_LIVE_TRACE_PROFILE_CSV=$out/trace_profile.csv")
  fi
  {
    echo "case=$name"
    echo "env=$envs"
    echo "aarch64_bin=$aarch64_bin"
    echo "aarch64_root=$aarch64_root"
    echo "threads=$threads"
    echo "runner_flags=${runner_flags[*]}"
    printf 'command='
    printf '%q ' env "RAYON_NUM_THREADS=$threads" "${env_args[@]}" "$aarch64_bin" \
      --manifest "$aarch64_root/manifest.csv" \
      --input-dir "$aarch64_root" \
      --output-dir "$out" \
      "${runner_flags[@]}"
    echo
  } > "$out/case_info.txt"
  set +e
  {
    echo "case=$name"
    echo "env=$envs"
    echo "start_utc=$(date -u +%Y%m%dT%H%M%SZ)"
    env RAYON_NUM_THREADS="$threads" "${env_args[@]}" "$aarch64_bin" \
      --manifest "$aarch64_root/manifest.csv" \
      --input-dir "$aarch64_root" \
      --output-dir "$out" \
      "${runner_flags[@]}"
    status=$?
    echo "end_utc=$(date -u +%Y%m%dT%H%M%SZ)"
    echo "exit_status=$status"
  } > "$log" 2>&1
  set -e

  if [[ "$status" -ne 0 || ! -f "$out/summary.csv" || ! -f "$out/timing_stats.csv" ]]; then
    printf '%s,FAILED,0,0.000,0,,,,,,,,,,,,,,\n' "$name" >> "$overview"
    continue
  fi

  det="$(awk -F, 'NR > 1 { s += $5 } END { print s + 0 }' "$out/summary.csv")"
  trace_roi_avg="$(awk -F, 'NR == 1 { for (i = 1; i <= NF; i++) if ($i == "trace_roi_count") col = i; next } col && NR > 1 { s += $col; n += 1 } END { if (n) printf "%.3f", s / n; else print "0.000" }' "$out/summary.csv")"
  trace_roi_max="$(awk -F, 'NR == 1 { for (i = 1; i <= NF; i++) if ($i == "trace_roi_count") col = i; next } col && NR > 1 { if ($col > m) m = $col } END { print m + 0 }' "$out/summary.csv")"
  timing="$out/timing_stats.csv"
  awk -F, -v case_name="$name" 'NR > 1 { print case_name "," $0 }' "$timing" >> "$stage_summary"
  printf '%s,OK,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s\n' \
    "$name" "$det" "$trace_roi_avg" "$trace_roi_max" \
    "$(stage_stat "$timing" detect_wall 2)" \
    "$(stage_stat "$timing" detect_wall 3)" \
    "$(stage_stat "$timing" detect_wall 4)" \
    "$(stage_stat "$timing" detect_wall 5)" \
    "$(stage_stat "$timing" detect_wall 6)" \
    "$(stage_stat "$timing" detect_wall 7)" \
    "$(stage_stat "$timing" internal_total 5)" \
    "$(stage_stat "$timing" mask_prep 5)" \
    "$(stage_stat "$timing" roi_quads 5)" \
    "$(stage_stat "$timing" trace_compact_quads 5)" \
    "$(stage_stat "$timing" append_hull_dp_quads 5)" \
    "$(stage_stat "$timing" append_boundary_extrema_quads 5)" \
    "$(stage_stat "$timing" decode_post 5)" \
    "$(stage_stat "$timing" final_postprocess 5)" >> "$overview"

  {
    echo "label,detections,detect_ms,internal_ms,roi_ms,trace_ms,hull_ms,boundary_ms,decode_ms,post_ms"
    awk -F, 'NR > 1 {
      printf "%s,%s,%.6f,%.6f,%.6f,%.6f,%.6f,%.6f,%.6f,%.6f\n",
        $1, $5, $6/1000.0, $7/1000.0, $17/1000.0, $18/1000.0,
        $19/1000.0, $20/1000.0, $25/1000.0, $37/1000.0
    }' "$out/summary.csv" | sort -t, -k3,3nr | head -11
  } > "$out/worst_frames.csv"
done < "$remote_dir/cases.tsv"
REMOTE_SCRIPT

remote_run_args=("$remote_dir" "$aarch64_root" "$aarch64_bin" "$threads" "$trace_profile")
remote_run_args+=("${runner_flags[@]}")
remote_run_command="bash -s --"
for remote_run_arg in "${remote_run_args[@]}"; do
  remote_run_command+=" $(printf '%q' "$remote_run_arg")"
done

set +e
ssh_remote_run "$remote_run_command" < "$remote_script" | tee "$local_dir/remote_stdout.log"
remote_run_status="${PIPESTATUS[0]}"
set -e
if [[ "$remote_run_status" -ne 0 ]]; then
  echo "remote aarch64 board run failed or timed out after $aarch64_remote_timeout (status=$remote_run_status)" | tee -a "$local_dir/remote_stdout.log" >&2
fi

mkdir -p "$local_dir/remote"
ssh_transfer "tar -C $remote_dir_q -cf - ." | tar -C "$local_dir/remote" -xf -

if [[ "$remote_run_status" -ne 0 ]]; then
  exit "$remote_run_status"
fi

cp "$local_dir/remote/remote_overview.csv" "$local_dir/overview.csv"
cp "$local_dir/remote/stage_summary.csv" "$local_dir/stage_summary.csv"
find "$local_dir/remote/results" -maxdepth 2 -name work_stats.csv -print | while read -r work_stats; do
  case_name="$(basename "$(dirname "$work_stats")")"
  cp "$work_stats" "$local_dir/${case_name}_work_stats.csv"
done

failed_cases_file="$local_dir/failed_cases.txt"
awk -F, 'NR > 1 && $2 != "OK" { print $1 "," $2 }' "$local_dir/overview.csv" > "$failed_cases_file"
failed_case_count="$(wc -l < "$failed_cases_file" | tr -d ' ')"
detection_mismatch_file="$local_dir/detection_mismatch_cases.txt"
: > "$detection_mismatch_file"
baseline_mismatch_file="$local_dir/baseline_mismatch_cases.txt"
: > "$baseline_mismatch_file"

compare_dir="$local_dir/detection_set_compare"
mkdir -p "$compare_dir/sets"
baseline_case="$(awk -F $'\t' 'NR == 1 { print $1 }' "$cases_tsv")"
baseline_set="$compare_dir/sets/${baseline_case}.set"
if [[ -n "$baseline_case" && -f "$local_dir/remote/results/$baseline_case/detections_all.csv" ]]; then
  awk -F, 'NR > 1 { print $1 "," $3 }' \
    "$local_dir/remote/results/$baseline_case/detections_all.csv" \
    | sort -u > "$baseline_set"
  baseline_rows="$compare_dir/sets/${baseline_case}.rows"
  tail -n +2 "$local_dir/remote/results/$baseline_case/detections_all.csv" | sort > "$baseline_rows"
  echo "case,baseline_case,baseline_rows,case_rows,missing_set_count,extra_set_count,missing_row_count,extra_row_count,missing_items,extra_items" > "$compare_dir/detection_set_diff.csv"
  while IFS=$'\t' read -r name _envs; do
    [[ -n "$name" ]] || continue
    detections_csv="$local_dir/remote/results/$name/detections_all.csv"
    [[ -f "$detections_csv" ]] || continue
    case_set="$compare_dir/sets/${name}.set"
    case_rows_file="$compare_dir/sets/${name}.rows"
    awk -F, 'NR > 1 { print $1 "," $3 }' "$detections_csv" | sort -u > "$case_set"
    tail -n +2 "$detections_csv" | sort > "$case_rows_file"
    missing_file="$compare_dir/${name}_missing_vs_${baseline_case}.txt"
    extra_file="$compare_dir/${name}_extra_vs_${baseline_case}.txt"
    missing_rows_file="$compare_dir/${name}_missing_rows_vs_${baseline_case}.txt"
    extra_rows_file="$compare_dir/${name}_extra_rows_vs_${baseline_case}.txt"
    comm -23 "$baseline_set" "$case_set" > "$missing_file"
    comm -13 "$baseline_set" "$case_set" > "$extra_file"
    comm -23 "$baseline_rows" "$case_rows_file" > "$missing_rows_file"
    comm -13 "$baseline_rows" "$case_rows_file" > "$extra_rows_file"
    baseline_row_count="$(wc -l < "$baseline_rows" | tr -d ' ')"
    case_row_count="$(wc -l < "$case_rows_file" | tr -d ' ')"
    missing_count="$(wc -l < "$missing_file" | tr -d ' ')"
    extra_count="$(wc -l < "$extra_file" | tr -d ' ')"
    missing_row_count="$(wc -l < "$missing_rows_file" | tr -d ' ')"
    extra_row_count="$(wc -l < "$extra_rows_file" | tr -d ' ')"
    missing_items="$(paste -sd ';' "$missing_file")"
    extra_items="$(paste -sd ';' "$extra_file")"
    printf '%s,%s,%s,%s,%s,%s,%s,%s,"%s","%s"\n' \
      "$name" "$baseline_case" "$baseline_row_count" "$case_row_count" \
      "$missing_count" "$extra_count" "$missing_row_count" "$extra_row_count" \
      "$missing_items" "$extra_items" \
      >> "$compare_dir/detection_set_diff.csv"
    if [[ "$name" != "$baseline_case" && ( "$missing_count" -gt 0 || "$extra_count" -gt 0 ) ]]; then
      printf '%s,missing=%s,extra=%s\n' "$name" "$missing_count" "$extra_count" \
        >> "$detection_mismatch_file"
    fi
  done < "$cases_tsv"
fi
detection_mismatch_count="$(wc -l < "$detection_mismatch_file" | tr -d ' ')"

baseline_compare_dir="$local_dir/baseline_compare"
if [[ -n "$baseline_csv" ]]; then
  mkdir -p "$baseline_compare_dir/sets"
  cp "$baseline_csv" "$baseline_compare_dir/baseline_detections_all.csv"
  baseline_name="$(basename "$baseline_csv")"
  baseline_set_external="$baseline_compare_dir/sets/baseline.set"
  baseline_rows_external="$baseline_compare_dir/sets/baseline.rows"
  awk -F, 'NR > 1 { print $1 "," $3 }' "$baseline_csv" | sort -u > "$baseline_set_external"
  tail -n +2 "$baseline_csv" | sort > "$baseline_rows_external"
  echo "case,baseline_csv,baseline_rows,case_rows,missing_set_count,extra_set_count,missing_row_count,extra_row_count,missing_items,extra_items" > "$baseline_compare_dir/detection_set_diff.csv"
  while IFS=$'\t' read -r name _envs; do
    [[ -n "$name" ]] || continue
    detections_csv="$local_dir/remote/results/$name/detections_all.csv"
    [[ -f "$detections_csv" ]] || continue
    case_set="$baseline_compare_dir/sets/${name}.set"
    case_rows_file="$baseline_compare_dir/sets/${name}.rows"
    awk -F, 'NR > 1 { print $1 "," $3 }' "$detections_csv" | sort -u > "$case_set"
    tail -n +2 "$detections_csv" | sort > "$case_rows_file"
    missing_file="$baseline_compare_dir/${name}_missing_vs_baseline.txt"
    extra_file="$baseline_compare_dir/${name}_extra_vs_baseline.txt"
    missing_rows_file="$baseline_compare_dir/${name}_missing_rows_vs_baseline.txt"
    extra_rows_file="$baseline_compare_dir/${name}_extra_rows_vs_baseline.txt"
    comm -23 "$baseline_set_external" "$case_set" > "$missing_file"
    comm -13 "$baseline_set_external" "$case_set" > "$extra_file"
    comm -23 "$baseline_rows_external" "$case_rows_file" > "$missing_rows_file"
    comm -13 "$baseline_rows_external" "$case_rows_file" > "$extra_rows_file"
    baseline_row_count="$(wc -l < "$baseline_rows_external" | tr -d ' ')"
    case_row_count="$(wc -l < "$case_rows_file" | tr -d ' ')"
    missing_count="$(wc -l < "$missing_file" | tr -d ' ')"
    extra_count="$(wc -l < "$extra_file" | tr -d ' ')"
    missing_row_count="$(wc -l < "$missing_rows_file" | tr -d ' ')"
    extra_row_count="$(wc -l < "$extra_rows_file" | tr -d ' ')"
    missing_items="$(paste -sd ';' "$missing_file")"
    extra_items="$(paste -sd ';' "$extra_file")"
    printf '%s,%s,%s,%s,%s,%s,%s,%s,"%s","%s"\n' \
      "$name" "$baseline_name" "$baseline_row_count" "$case_row_count" \
      "$missing_count" "$extra_count" "$missing_row_count" "$extra_row_count" \
      "$missing_items" "$extra_items" \
      >> "$baseline_compare_dir/detection_set_diff.csv"
    if [[ "$missing_count" -gt 0 || "$extra_count" -gt 0 ]]; then
      printf '%s,missing=%s,extra=%s\n' "$name" "$missing_count" "$extra_count" \
        >> "$baseline_mismatch_file"
    fi
  done < "$cases_tsv"
fi
baseline_mismatch_count="$(wc -l < "$baseline_mismatch_file" | tr -d ' ')"

reference_mismatch_file="$local_dir/reference_mismatch_cases.txt"
: > "$reference_mismatch_file"
reference_mismatch_count=0
if [[ -n "$reference_fixture" ]]; then
  reference_detections="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["accepted_reference"]["detections"])' "$reference_fixture")"
  reference_sha="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["accepted_reference"]["detections_csv_sha256"])' "$reference_fixture")"
  cp "$reference_fixture" "$local_dir/reference_fixture.json"
  echo "case,detections,sha256,count_match,payload_match" > "$local_dir/reference_verification.csv"
  while IFS=$'\t' read -r name _envs; do
    [[ -n "$name" ]] || continue
    detections_csv="$local_dir/remote/results/$name/detections_all.csv"
    [[ -f "$detections_csv" ]] || continue
    detections="$(awk 'END { print (NR > 0 ? NR - 1 : 0) }' "$detections_csv")"
    payload_sha="$(sha256sum "$detections_csv" | awk '{print $1}')"
    count_match=0
    payload_match=0
    [[ "$detections" -eq "$reference_detections" ]] && count_match=1
    [[ "$payload_sha" == "$reference_sha" ]] && payload_match=1
    printf '%s,%s,%s,%s,%s\n' \
      "$name" "$detections" "$payload_sha" "$count_match" "$payload_match" \
      >> "$local_dir/reference_verification.csv"
    if [[ "$count_match" -ne 1 || "$payload_match" -ne 1 ]]; then
      printf '%s,detections=%s,expected=%s,sha256=%s,expected_sha256=%s\n' \
        "$name" "$detections" "$reference_detections" "$payload_sha" "$reference_sha" \
        >> "$reference_mismatch_file"
    fi
  done < "$cases_tsv"
  reference_mismatch_count="$(wc -l < "$reference_mismatch_file" | tr -d ' ')"
fi

{
  echo "aarch64 board fastedge test run"
  echo
  echo "saved=$local_dir"
  echo "latest=$out_root/latest"
  echo "run_id=$run_id"
  echo "git_head=$git_head"
  echo "source_tree_sha256=$source_tree_sha"
  echo "binary_sha256=$bin_sha"
  echo "remote_binary_sha256=$remote_bin_sha"
  echo "aarch64_host=$aarch64_host"
  echo "aarch64_root=$aarch64_root"
  echo "threads=$threads"
  echo "repeats=$repeats"
  echo "failed_case_count=$failed_case_count"
  echo "detection_mismatch_count=$detection_mismatch_count"
  echo "baseline_mismatch_count=$baseline_mismatch_count"
  echo "reference_mismatch_count=$reference_mismatch_count"
  echo
  echo "[overview]"
  cat "$local_dir/overview.csv"
  if [[ -f "$compare_dir/detection_set_diff.csv" ]]; then
    echo
    echo "[detection_set_diff]"
    cat "$compare_dir/detection_set_diff.csv"
  fi
  if [[ -f "$baseline_compare_dir/detection_set_diff.csv" ]]; then
    echo
    echo "[baseline_compare]"
    cat "$baseline_compare_dir/detection_set_diff.csv"
  fi
} > "$local_dir/SUMMARY.txt"

archive_manifest_tmp="$(mktemp)"
tmp_files+=("$archive_manifest_tmp")
find "$local_dir" -type f \
  ! -name archive_files.sha256 \
  ! -name archive_tree.sha256 \
  -print0 \
  | sort -z \
  | xargs -0 sha256sum > "$archive_manifest_tmp"
archive_tree_sha="$(sha256sum "$archive_manifest_tmp" | awk '{print $1}')"
mv "$archive_manifest_tmp" "$local_dir/archive_files.sha256"
tmp_files=("${tmp_files[@]/$archive_manifest_tmp}")
printf '%s  archive_files.sha256\n' "$archive_tree_sha" > "$local_dir/archive_tree.sha256"

if [[ "$keep_remote" -eq 0 ]]; then
  ssh_transfer "rm -rf $remote_dir_q" || true
fi

echo
echo "saved=$local_dir"
echo "latest=$out_root/latest"
echo "overview=$local_dir/overview.csv"
echo "stage_summary=$local_dir/stage_summary.csv"
echo "archive_tree_sha256=$archive_tree_sha"
cat "$local_dir/overview.csv"

if [[ "$detection_mismatch_count" -gt 0 && "$allow_fail" -eq 0 ]]; then
  echo "detection_mismatches=$local_dir/detection_mismatch_cases.txt" >&2
  cat "$detection_mismatch_file" >&2
  exit 1
fi

if [[ "$baseline_mismatch_count" -gt 0 && "$allow_fail" -eq 0 ]]; then
  echo "baseline_mismatches=$local_dir/baseline_mismatch_cases.txt" >&2
  cat "$baseline_mismatch_file" >&2
  exit 1
fi

if [[ "$reference_mismatch_count" -gt 0 && "$allow_fail" -eq 0 ]]; then
  echo "reference_mismatches=$reference_mismatch_file" >&2
  cat "$reference_mismatch_file" >&2
  exit 1
fi

if [[ "$failed_case_count" -gt 0 && "$allow_fail" -eq 0 ]]; then
  echo "failed_cases=$local_dir/failed_cases.txt" >&2
  cat "$failed_cases_file" >&2
  exit 1
fi
