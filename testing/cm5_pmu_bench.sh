#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage:
  testing/cm5_pmu_bench.sh --bin REMOTE_BIN --out-dir DIR [bench args...]

Runs the CM5 ArUco benchmark under /tmp/eidos_pmu_wrap and writes both the normal
benchmark report and PMU counters. Arguments after -- are passed directly to the
benchmark binary.

Options:
  --host HOST             SSH host. Defaults to root@172.31.250.1.
  --bin PATH              Remote benchmark binary path.
  --out-dir DIR           Local output directory.
  --remote-out-dir DIR    Remote output directory. Defaults to /tmp/eidos_pmu_bench.
  --pmu-wrap PATH         Remote PMU wrapper. Defaults to /tmp/eidos_pmu_wrap.
  --events LIST           PMU event list. Defaults to two hardware-safe passes.
  -h, --help              Show this help.

Default event passes:
  cpu_cycles,inst_retired,br_pred,br_mis_pred,l1d_cache,l1d_cache_refill
  l2d_cache,l2d_cache_refill,l3d_cache,l3d_cache_refill,mem_access,stall_backend

Example:
  testing/cm5_pmu_bench.sh \
    --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter \
    --out-dir metrics/current/cm5/pmu -- \
    --profile cm5-golden-2995 \
    --raw-gray /var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw \
    --width 1280 --height 800 --total-only --total-stage-timing
USAGE
}

host="root@172.31.250.1"
remote_bin=""
out_dir=""
remote_out_dir="/tmp/eidos_pmu_bench"
pmu_wrap="/tmp/eidos_pmu_wrap"
events=""
bench_args=()

while [[ $# -gt 0 ]]; do
  case "$1" in
    --host) host="$2"; shift 2 ;;
    --bin) remote_bin="$2"; shift 2 ;;
    --out-dir) out_dir="$2"; shift 2 ;;
    --remote-out-dir) remote_out_dir="$2"; shift 2 ;;
    --pmu-wrap) pmu_wrap="$2"; shift 2 ;;
    --events) events="$2"; shift 2 ;;
    --) shift; bench_args=("$@"); break ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

if [[ -z "$remote_bin" || -z "$out_dir" ]]; then
  usage >&2
  exit 2
fi

mkdir -p "$out_dir"

ssh_opts=(
  -o ConnectTimeout=10
  -o PreferredAuthentications=password
  -o PubkeyAuthentication=no
  -o StrictHostKeyChecking=no
  -o UserKnownHostsFile=/tmp/eidos_cm5_known_hosts
)

sshpass -p root ssh "${ssh_opts[@]}" "$host" "test -x '$pmu_wrap'" || {
  echo "remote PMU wrapper not found or not executable: $pmu_wrap" >&2
  echo "install/build eidos_pmu_wrap on the CM5 before using this script" >&2
  exit 1
}

sshpass -p root ssh "${ssh_opts[@]}" "$host" "mkdir -p '$remote_out_dir'"

remote_report="$remote_out_dir/report.md"
remote_pmu="$remote_out_dir/pmu.csv"
remote_stderr="$remote_out_dir/stderr.txt"

if [[ -n "$events" ]]; then
  event_groups=("$events")
else
  event_groups=(
    "cpu_cycles,inst_retired,br_pred,br_mis_pred,l1d_cache,l1d_cache_refill"
    "l2d_cache,l2d_cache_refill,l3d_cache,l3d_cache_refill,mem_access,stall_backend"
  )
fi

{
  for group in "${event_groups[@]}"; do
    printf 'EIDOS_PMU_EVENTS=%q %q %q ' "$group" "$pmu_wrap" "$remote_bin"
    printf '%q ' "${bench_args[@]}"
    printf -- '--out %q\n' "$remote_report"
  done
} > "$out_dir/command.txt"

: > "$out_dir/pmu.csv"
: > "$out_dir/stderr.txt"
first_group="1"
group_index=0
for group in "${event_groups[@]}"; do
  remote_group_pmu="$remote_out_dir/pmu_${group_index}.csv"
  remote_group_stderr="$remote_out_dir/stderr_${group_index}.txt"
  sshpass -p root ssh "${ssh_opts[@]}" "$host" \
    "EIDOS_PMU_EVENTS='$group' '$pmu_wrap' '$remote_bin' $(printf '%q ' "${bench_args[@]}") --out '$remote_report' > '$remote_group_pmu' 2> '$remote_group_stderr'"
  if [[ "$first_group" == "1" ]]; then
    sshpass -p root ssh "${ssh_opts[@]}" "$host" "awk 'NR==1 { print \"group,\" \$0 } NR>1 { print \"$group,\" \$0 }' '$remote_group_pmu'" >> "$out_dir/pmu.csv"
    first_group="0"
  else
    sshpass -p root ssh "${ssh_opts[@]}" "$host" "awk 'NR>1 { print \"$group,\" \$0 }' '$remote_group_pmu'" >> "$out_dir/pmu.csv"
  fi
  sshpass -p root ssh "${ssh_opts[@]}" "$host" "cat '$remote_group_stderr'" >> "$out_dir/stderr.txt"
  group_index=$((group_index + 1))
done

sshpass -p root ssh "${ssh_opts[@]}" "$host" "cat '$remote_report'" > "$out_dir/report.md"

echo "Wrote $out_dir/report.md and $out_dir/pmu.csv"
