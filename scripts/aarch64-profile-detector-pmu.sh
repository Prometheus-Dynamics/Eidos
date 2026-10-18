#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
usage: scripts/aarch64-profile-detector-pmu.sh [options] [-- detector args...]

Build and upload the production-parity eidos_detect_image binary, then run the
aarch64 board still suite with PMU counters enabled only around each loaded-image detector
call. Input loading and result writing are excluded from both timing and PMU.

Options:
  --host USER@HOST       board ssh target. Default: $EIDOS_AARCH64_HOST (required)
  --pass PASS            sshpass password. Default: root. Empty uses plain ssh.
  --remote-root DIR      aarch64 board still-suite dir with manifest.csv.
  --threads N            RAYON_NUM_THREADS for detector. Default: 2
  --out DIR              Local output dir. Default: metrics/aarch64-pmu-runs/<run_id>
  --case-env ENV         Extra detector env string, e.g. 'FASTEDGE_FOO=1 BAR=2'
  --events CSV           PMU event names to collect. Use at most five to avoid
                         hardware multiplexing on Cortex-A76.
  --no-build             Reuse the existing cross-built detector binary.
  --help                 Show this help.

Everything after "--" is passed to eidos_detect_image.
USAGE
}

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

host="${EIDOS_AARCH64_HOST:-}"
pass="${EIDOS_AARCH64_PASS:-root}"
remote_root="${EIDOS_AARCH64_ROOT:?set EIDOS_AARCH64_ROOT to the stills directory on the board}"
threads="${RAYON_NUM_THREADS:-2}"
case_env="${EIDOS_AARCH64_CASE_ENV:-}"
events="${EIDOS_AARCH64_PMU_EVENTS:-}"
out_root="${EIDOS_AARCH64_PMU_OUT_ROOT:-metrics/aarch64-pmu-runs}"
detector_args=()
build=1

while [[ $# -gt 0 ]]; do
  case "$1" in
    --host)
      host="$2"; shift 2 ;;
    --pass)
      pass="$2"; shift 2 ;;
    --remote-root)
      remote_root="$2"; shift 2 ;;
    --threads)
      threads="$2"; shift 2 ;;
    --out)
      out_root="$2"; shift 2 ;;
    --case-env)
      case_env="$2"; shift 2 ;;
    --events)
      events="$2"; shift 2 ;;
    --no-build)
      build=0; shift ;;
    --help|-h)
      usage; exit 0 ;;
    --)
      shift
      detector_args+=("$@")
      break ;;
    *)
      echo "unknown argument: $1" >&2
      usage >&2
      exit 2 ;;
  esac
done

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "missing required command: $1" >&2
    exit 1
  }
}

need_cmd cross
need_cmd ssh
need_cmd tar
if [[ -n "$pass" ]]; then
  need_cmd sshpass
fi

ssh_opts=(-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR)
[[ -n "${host}" ]] || { echo "error: no board: pass --host USER@HOST or set EIDOS_AARCH64_HOST" >&2; exit 2; }
ssh_base=(ssh "${ssh_opts[@]}" "$host")
if [[ -n "$pass" ]]; then
  ssh_base=(sshpass -p "$pass" ssh "${ssh_opts[@]}" "$host")
fi

run_id="$(date -u +%Y%m%dT%H%M%SZ)_$(git rev-parse --short=12 HEAD 2>/dev/null || echo nogit)"
out_dir="$out_root/$run_id"
remote_dir="/tmp/eidos_aarch64_pmu_$run_id"
mkdir -p "$out_dir"

target="aarch64-unknown-linux-gnu"
features="${EIDOS_AARCH64_FEATURES:-csv,neon,rayon}"
rustflags="${RUSTFLAGS:--C target-cpu=cortex-a76}"
detector_bin="target/$target/release/eidos_detect_image"

echo "building detector..."
if [[ "$build" -eq 1 ]]; then
  RUSTFLAGS="$rustflags" cross build -p eidos-examples --bin eidos_detect_image --release --target "$target" --features "$features" \
    > "$out_dir/build_detector.log" 2>&1
fi
[[ -x "$detector_bin" ]] || { echo "missing detector binary: $detector_bin" >&2; exit 1; }

detector_sha="$(sha256sum "$detector_bin" | awk '{print $1}')"
{
  echo "run_id=$run_id"
  echo "host=$host"
  echo "remote_root=$remote_root"
  echo "threads=$threads"
  echo "features=$features"
  echo "RUSTFLAGS=$rustflags"
  echo "case_env=$case_env"
  echo "events=$events"
  echo "build=$build"
  echo "detector_sha256=$detector_sha"
  printf 'detector_args='
  printf '%q ' "${detector_args[@]}"
  echo
} > "$out_dir/provenance.txt"

remote_dir_q="$(printf '%q' "$remote_dir")"
"${ssh_base[@]}" "rm -rf $remote_dir_q && mkdir -p $remote_dir_q/out"
"${ssh_base[@]}" "cat > $remote_dir_q/eidos_detect_image && chmod +x $remote_dir_q/eidos_detect_image" < "$detector_bin"

remote_root_q="$(printf '%q' "$remote_root")"
threads_q="$(printf '%q' "$threads")"
case_env_q="$(printf '%q' "$case_env")"
events_q="$(printf '%q' "$events")"

remote_script="$out_dir/remote_run.sh"
cat > "$remote_script" <<'REMOTE'
#!/usr/bin/env bash
set -euo pipefail
remote_dir="$1"
remote_root="$2"
threads="$3"
case_env="$4"
events="$5"
shift 5

echo "device=$(hostname)"
uname -a
lscpu | sed -n '1,28p'
echo "perf_event_paranoid=$(cat /proc/sys/kernel/perf_event_paranoid 2>/dev/null || true)"
echo "governor=$(cat /sys/devices/system/cpu/cpufreq/policy0/scaling_governor 2>/dev/null || true)"
echo "freq=$(cat /sys/devices/system/cpu/cpufreq/policy0/scaling_cur_freq 2>/dev/null || true)"
echo "irqs_before:"
cat /proc/interrupts | sed -n '1,45p'

env_args=()
if [[ -n "$case_env" ]]; then
  # shellcheck disable=SC2206
  env_args=($case_env)
fi

taskset_cmd=()
if command -v taskset >/dev/null 2>&1; then
  taskset_cmd=(taskset -c 1,2)
fi

env RAYON_NUM_THREADS="$threads" \
  EIDOS_LOADED_CALL_PMU_CSV="$remote_dir/out/loaded_call_pmu.csv" \
  EIDOS_LOADED_CALL_PMU_EVENTS="$events" \
  "${env_args[@]}" "${taskset_cmd[@]}" "$remote_dir/eidos_detect_image" \
  --manifest "$remote_root/manifest.csv" \
  --input-dir "$remote_root" \
  --output-dir "$remote_dir/out" \
  "$@"

echo "irqs_after:"
cat /proc/interrupts | sed -n '1,45p'
REMOTE

printf 'remote command: '
printf '%q ' bash -s -- "$remote_dir" "$remote_root" "$threads" "$case_env" "$events" "${detector_args[@]}"
echo

"${ssh_base[@]}" "bash -s -- $remote_dir_q $remote_root_q $threads_q $case_env_q $events_q ${detector_args[*]@Q}" \
  < "$remote_script" | tee "$out_dir/remote_stdout.log"

mkdir -p "$out_dir/remote"
"${ssh_base[@]}" "tar -C $remote_dir_q -cf - ." | tar -C "$out_dir/remote" -xf -

cp "$out_dir/remote/out/loaded_call_pmu.csv" "$out_dir/pmu_counters.csv"
cp "$out_dir/remote/out/timing_stats.csv" "$out_dir/timing_stats.csv" 2>/dev/null || true
cp "$out_dir/remote/out/summary.csv" "$out_dir/summary.csv" 2>/dev/null || true

echo "saved: $out_dir"
