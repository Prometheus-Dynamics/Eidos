#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
usage: scripts/cm5-v1-mask-micro-suite.sh [options]

Runs the v1_mask_bitpack mask/CC harness on the CM5 over the 78-image still set.
The timed section is already-loaded image bytes in memory -> produced mask/CC/detector data.

Options:
  --case NAME:MODE:ARGS   Case to run. May be repeated. ARGS are optional extra CLI args.
  --case NAME:ENV:MODE:ARGS
                          Case with comma-separated env overrides.
  --warmups N             Warmups per image/case. Default: 5.
  --repeats N             Timed repeats per image/case. Default: 30.
  --threads N             RAYON_NUM_THREADS on CM5. Default: 2.
  --out DIR               Local archive root. Default: metrics/cm5-v1-mask-micro-suite.
  --host USER@HOST        CM5 ssh target. Default: root@172.31.250.1.
  --pass PASS             sshpass password. Default: root. Empty uses plain ssh.
  --remote-root DIR       CM5 still-suite dir. Default: local78_20260605.
  --remote-bin PATH       Remote harness path. Default: /tmp/v1_mask_bitpack_current.
  --no-build              Reuse local cross-built v1_mask_bitpack.
  --no-upload             Do not upload, but still verify remote hash.
  --keep-remote           Leave the remote run directory on CM5.

Default cases:
  rowrun_cc_v0:rowrun-cc:--threshold 6 --min-range 11 --mixed-cell-min-range 10 --merge-gap 0
  fused_cc_v1:direct-bitpack-fused-cc-no-bitpack:--threshold 6 --min-range 11 --mixed-cell-min-range 10 --merge-gap 0
  detector_v1:v1-detector:--threshold 6 --min-range 11 --mixed-cell-min-range 10 --merge-gap 0

The archive contains combined_samples.csv and summary_by_case_stage.csv. The p95
values in summary_by_case_stage.csv are computed from all raw timing samples for
that case, not from per-image p95 summaries.
USAGE
}

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

cm5_host="${CM5_HOST:-root@172.31.250.1}"
cm5_pass="${CM5_PASS:-root}"
cm5_root="${CM5_ROOT:-/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605}"
remote_bin="${CM5_V1_MASK_BIN:-/tmp/v1_mask_bitpack_current}"
out_root="${CM5_V1_MASK_OUT:-metrics/cm5-v1-mask-micro-suite}"
target="${CM5_TARGET:-aarch64-unknown-linux-gnu}"
features="${CM5_BENCH_FEATURES:-neon,rayon}"
rustflags="${RUSTFLAGS:--C target-cpu=cortex-a76}"
threads="${RAYON_NUM_THREADS:-2}"
warmups=5
repeats=30
build=1
upload=1
keep_remote=0
cases=()

while [[ $# -gt 0 ]]; do
  case "$1" in
    --case)
      [[ $# -ge 2 ]] || { echo "missing value for --case" >&2; exit 2; }
      cases+=("$2")
      shift 2
      ;;
    --warmups)
      [[ $# -ge 2 ]] || { echo "missing value for --warmups" >&2; exit 2; }
      warmups="$2"
      shift 2
      ;;
    --repeats)
      [[ $# -ge 2 ]] || { echo "missing value for --repeats" >&2; exit 2; }
      repeats="$2"
      shift 2
      ;;
    --threads)
      [[ $# -ge 2 ]] || { echo "missing value for --threads" >&2; exit 2; }
      threads="$2"
      shift 2
      ;;
    --out)
      [[ $# -ge 2 ]] || { echo "missing value for --out" >&2; exit 2; }
      out_root="$2"
      shift 2
      ;;
    --host)
      [[ $# -ge 2 ]] || { echo "missing value for --host" >&2; exit 2; }
      cm5_host="$2"
      shift 2
      ;;
    --pass)
      [[ $# -ge 2 ]] || { echo "missing value for --pass" >&2; exit 2; }
      cm5_pass="$2"
      shift 2
      ;;
    --remote-root)
      [[ $# -ge 2 ]] || { echo "missing value for --remote-root" >&2; exit 2; }
      cm5_root="$2"
      shift 2
      ;;
    --remote-bin)
      [[ $# -ge 2 ]] || { echo "missing value for --remote-bin" >&2; exit 2; }
      remote_bin="$2"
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
    --keep-remote)
      keep_remote=1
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
  cases=(
    "rowrun_cc_v0:rowrun-cc:--threshold 6 --min-range 11 --mixed-cell-min-range 10 --merge-gap 0"
    "fused_cc_v1:direct-bitpack-fused-cc-no-bitpack:--threshold 6 --min-range 11 --mixed-cell-min-range 10 --merge-gap 0"
    "detector_v1:v1-detector:--threshold 6 --min-range 11 --mixed-cell-min-range 10 --merge-gap 0"
  )
fi

for n in "$warmups" "$repeats" "$threads"; do
  [[ "$n" =~ ^[0-9]+$ ]] || { echo "numeric option expected, got: $n" >&2; exit 2; }
done
[[ "$repeats" -gt 0 ]] || { echo "--repeats must be > 0" >&2; exit 2; }

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || { echo "missing required command: $1" >&2; exit 127; }
}
need_cmd awk
need_cmd date
need_cmd git
need_cmd python3
need_cmd scp
need_cmd sha256sum
need_cmd ssh
need_cmd tar
if [[ "$build" -eq 1 ]]; then
  need_cmd cross
fi
if [[ -n "$cm5_pass" ]]; then
  need_cmd sshpass
fi

ssh_opts=(-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR -o ConnectTimeout=10)
ssh_base=(ssh "${ssh_opts[@]}" "$cm5_host")
scp_base=(scp -O "${ssh_opts[@]}")
if [[ -n "$cm5_pass" ]]; then
  ssh_base=(sshpass -p "$cm5_pass" ssh "${ssh_opts[@]}" "$cm5_host")
  scp_base=(sshpass -p "$cm5_pass" scp -O "${ssh_opts[@]}")
fi

bin_path="target/$target/release/v1_mask_bitpack"
build_log="$(mktemp)"
if [[ "$build" -eq 1 ]]; then
  {
    printf 'command=RUSTFLAGS=%q cross build -p eidos-benches --bin v1_mask_bitpack --release --target %q --features %q\n' "$rustflags" "$target" "$features"
    RUSTFLAGS="$rustflags" cross build -p eidos-benches --bin v1_mask_bitpack --release --target "$target" --features "$features"
  } 2>&1 | tee "$build_log"
else
  echo "build skipped by --no-build" > "$build_log"
fi
[[ -x "$bin_path" ]] || { echo "missing built binary: $bin_path" >&2; exit 1; }

git_head="$(git rev-parse HEAD 2>/dev/null || echo unknown)"
git_short="${git_head:0:12}"
bin_sha="$(sha256sum "$bin_path" | awk '{print $1}')"
bin_short="${bin_sha:0:12}"
source_short="$(git status --short | sha256sum | awk '{print substr($1,1,12)}')"
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
run_id="${stamp}_${git_short}_${source_short}_${bin_short}"
local_dir="$out_root/$run_id"
remote_dir="/tmp/eidos_v1_mask_micro_${run_id}"
mkdir -p "$local_dir"
ln -sfn "$run_id" "$out_root/latest"
mv "$build_log" "$local_dir/build.log"
cp "$bin_path" "$local_dir/v1_mask_bitpack"
chmod +x "$local_dir/v1_mask_bitpack"
sha256sum "$local_dir/v1_mask_bitpack" > "$local_dir/archived_binary.sha256"
git diff --binary > "$local_dir/git_diff_worktree.patch" || true
git diff --cached --binary > "$local_dir/git_diff_cached.patch" || true
git status --short > "$local_dir/git_status_short.txt" || true

cases_tsv="$local_dir/cases.tsv"
: > "$cases_tsv"
for spec in "${cases[@]}"; do
  name="${spec%%:*}"
  rest="${spec#*:}"
  envs="-"
  first="${rest%%:*}"
  if [[ "$first" == *"="* ]]; then
    envs="$first"
    rest="${rest#*:}"
  fi
  mode="${rest%%:*}"
  extra=""
  if [[ "$rest" == *:* ]]; then
    extra="${rest#*:}"
  fi
  [[ -n "$name" && -n "$mode" && "$name" != "$spec" ]] || {
    echo "case must be NAME:MODE:ARGS, got: $spec" >&2
    exit 2
  }
  [[ "$name" =~ ^[A-Za-z0-9_.-]+$ ]] || {
    echo "case name must be filesystem-safe, got: $name" >&2
    exit 2
  }
  printf '%s\t%s\t%s\t%s\n' "$name" "$envs" "$mode" "$extra" >> "$cases_tsv"
done

{
  echo "run_id=$run_id"
  echo "utc=$stamp"
  echo "repo_root=$repo_root"
  echo "git_head=$git_head"
  echo "bin_path=$bin_path"
  echo "bin_sha256=$bin_sha"
  echo "target=$target"
  echo "features=$features"
  echo "RUSTFLAGS=$rustflags"
  echo "cm5_host=$cm5_host"
  echo "cm5_root=$cm5_root"
  echo "remote_bin=$remote_bin"
  echo "remote_dir=$remote_dir"
  echo "threads=$threads"
  echo "warmups=$warmups"
  echo "repeats=$repeats"
  echo
  echo "[cases]"
  cat "$cases_tsv"
} > "$local_dir/run_info.txt"

"${ssh_base[@]}" "rm -rf $(printf '%q' "$remote_dir") && mkdir -p $(printf '%q' "$remote_dir")/results $(printf '%q' "$remote_dir")/logs"
if [[ "$upload" -eq 1 ]]; then
  "${scp_base[@]}" "$bin_path" "$cm5_host:$remote_bin"
  "${ssh_base[@]}" "chmod +x $(printf '%q' "$remote_bin")"
fi
remote_sha="$("${ssh_base[@]}" "sha256sum $(printf '%q' "$remote_bin")" | awk '{print $1}')"
echo "$remote_sha  $remote_bin" > "$local_dir/remote_binary.sha256"
if [[ "$remote_sha" != "$bin_sha" ]]; then
  echo "remote binary sha mismatch: local=$bin_sha remote=$remote_sha" >&2
  exit 1
fi

"${scp_base[@]}" "$cases_tsv" "$cm5_host:$remote_dir/cases.tsv"

remote_script="$local_dir/remote_run.sh"
cat > "$remote_script" <<'REMOTE_SCRIPT'
#!/usr/bin/env bash
set -euo pipefail
remote_dir="$1"
cm5_root="$2"
remote_bin="$3"
threads="$4"
warmups="$5"
repeats="$6"

{
  echo "utc=$(date -u +%Y%m%dT%H%M%SZ)"
  echo "hostname=$(hostname 2>/dev/null || true)"
  echo "uname=$(uname -a 2>/dev/null || true)"
  echo "cm5_root=$cm5_root"
  echo "remote_bin=$remote_bin"
  echo "threads=$threads"
  sha256sum "$remote_bin" 2>/dev/null || true
  command -v lscpu >/dev/null 2>&1 && lscpu || true
} > "$remote_dir/device_info.txt"

mkdir -p "$remote_dir/pgm"
find "$cm5_root" -maxdepth 1 -type f -name '*.gray.raw' | sort | while IFS= read -r raw_path; do
  raw_file="${raw_path##*/}"
  label="${raw_file%.gray.raw}"
  raw_bytes="$(wc -c < "$raw_path" | tr -d ' ')"
  case "$raw_bytes" in
    1228800)
      width=1280
      height=960
      ;;
    921600)
      width=1280
      height=720
      ;;
    307200)
      width=640
      height=480
      ;;
    *)
      width=0
      height=0
      ;;
  esac
  if [[ "$width" -gt 0 && "$height" -gt 0 ]]; then
    input="$remote_dir/pgm/$label.pgm"
    printf 'P5\n%s %s\n255\n' "$width" "$height" > "$input"
    cat "$raw_path" >> "$input"
    printf '%s\t%s\n' "$label" "$input"
  else
    echo "skipping raw with unknown dimensions: $raw_path bytes=$raw_bytes" >&2
  fi
done > "$remote_dir/images.tsv"

combined="$remote_dir/combined_samples.csv"
echo "case,label,sample,prepare_ms,prepare_cell_stats_ms,prepare_regular_grid_ms,prepare_shifted_grid_ms,emit_ms,pack_bits_ms,cc_emit_runs_ms,cc_label_ms,v1_frontend_total_ms,image_in_to_data_out_ms,detector_total_ms,detector_timing_total_ms,detector_source_setup_ms,detector_external_cc_ingest_prebuild_ms,detector_materialize_compact_runs_ms,detector_roi_quads_ms,detector_trace_compact_quads_ms,detector_append_hull_dp_quads_ms,detector_append_boundary_extrema_quads_ms,detector_predecode_edge_refine_ms,detector_quad_dedup_ms,detector_decode_base_ms,detector_build_primary_variants_ms,detector_filter_primary_variants_ms,detector_pregate_primary_variants_ms,detector_decode_primary_variants_ms,detector_decode_primary_core_ms,detector_failed_local_filter_build_ms,detector_failed_local_initial_filter_ms,detector_failed_local_edge_refine_build_ms,detector_failed_local_split_build_ms,detector_failed_local_transform_build_ms,detector_failed_local_refilter_ms,detector_failed_local_decode_ms,detector_failed_extra_perspective_build_ms,detector_failed_extra_perspective_decode_ms,detector_failed_fine_filter_build_ms,detector_failed_fine_decode_ms,detector_lattice_rescue_decode_ms,detector_prepare_supplemental_source_ms,detector_pregate_supplemental_source_ms,detector_build_supplemental_variants_ms,detector_pregate_supplemental_variants_ms,detector_decode_supplemental_variants_ms,detector_decode_post_ms,detector_final_postprocess_ms,detector_final_detection_dedup_ms,detector_final_geom_cleanup_ms,mask_pixels,row_runs,active_cells,candidate_pixels,threshold_chunks16,full_cells,mixed_cells,cleared_bytes,cc_run_count,cc_labels,cc_unions,cc_finds,cc_prev_scans,cc_same_hit_rows,detections,detector_trace_roi_count,detector_roi_quad_count_before_dedup,detector_roi_quad_count_after_dedup,detector_cc_run_count,detector_cc_label_count,detector_compact_run_count,detector_base_extra_decode_quad_count,detector_primary_variant_quad_count,detector_primary_core_added_detection_count,detector_failed_local_source_quad_count,detector_failed_local_variant_quad_count,detector_failed_local_split_generated_count,detector_failed_local_split_pregate_attempt_count,detector_failed_local_split_pregate_reject_count,detector_failed_local_split_accept_count,detector_failed_local_added_detection_count,detector_final_after_detection_dedup_count,detector_final_after_geom_cleanup_count" > "$combined"

while IFS=$'\t' read -r case_name envs mode extra_args; do
  [[ -n "$case_name" ]] || continue
  case_dir="$remote_dir/results/$case_name"
  mkdir -p "$case_dir"
  while IFS=$'\t' read -r label input; do
    out="$case_dir/$label"
    mkdir -p "$out"
    log="$remote_dir/logs/${case_name}_${label}.log"
    read -r -a extra <<< "${extra_args:-}"
    env_args=()
    if [[ -n "${envs:-}" && "$envs" != "-" ]]; then
      IFS=',' read -r -a env_args <<< "$envs"
    fi
    {
      echo "case=$case_name"
      echo "env=$envs"
      echo "label=$label"
      echo "input=$input"
      printf 'command='
      printf '%q ' env "RAYON_NUM_THREADS=$threads" "${env_args[@]}" "$remote_bin" --input "$input" --output-dir "$out" --mode "$mode" --warmups "$warmups" --repeats "$repeats" "${extra[@]}"
      echo
      env RAYON_NUM_THREADS="$threads" "${env_args[@]}" "$remote_bin" --input "$input" --output-dir "$out" --mode "$mode" --warmups "$warmups" --repeats "$repeats" "${extra[@]}"
    } > "$log" 2>&1
    awk -F, -v c="$case_name" -v l="$label" 'NR > 1 { print c "," l "," $0 }' "$out/timing_samples.csv" >> "$combined"
  done < "$remote_dir/images.tsv"
done < "$remote_dir/cases.tsv"
REMOTE_SCRIPT
chmod +x "$remote_script"
"${scp_base[@]}" "$remote_script" "$cm5_host:$remote_dir/remote_run.sh"
"${ssh_base[@]}" "bash $(printf '%q' "$remote_dir/remote_run.sh") $(printf '%q' "$remote_dir") $(printf '%q' "$cm5_root") $(printf '%q' "$remote_bin") $(printf '%q' "$threads") $(printf '%q' "$warmups") $(printf '%q' "$repeats")"

tar_path="$local_dir/remote_results.tar"
"${ssh_base[@]}" "tar -C $(printf '%q' "$remote_dir") -cf - ." > "$tar_path"
mkdir -p "$local_dir/remote"
tar -C "$local_dir/remote" -xf "$tar_path"

python3 - "$local_dir/remote/combined_samples.csv" "$local_dir/summary_by_case_stage.csv" <<'PY'
import csv, math, statistics, sys
src, dst = sys.argv[1], sys.argv[2]
stages = [
    "prepare_ms", "prepare_cell_stats_ms", "prepare_regular_grid_ms",
    "prepare_shifted_grid_ms", "emit_ms", "cc_emit_runs_ms", "cc_label_ms",
    "v1_frontend_total_ms", "image_in_to_data_out_ms", "detector_total_ms",
    "detector_timing_total_ms", "detector_external_cc_ingest_prebuild_ms",
    "detector_roi_quads_ms", "detector_trace_compact_quads_ms",
    "detector_append_hull_dp_quads_ms", "detector_append_boundary_extrema_quads_ms",
    "detector_decode_post_ms", "detector_final_postprocess_ms",
]
rows = list(csv.DictReader(open(src, newline="")))
by = {}
for row in rows:
    case = row["case"]
    for stage in stages:
        try:
            value = float(row[stage])
        except (KeyError, ValueError):
            continue
        by.setdefault((case, stage), []).append(value)

def pct(values, q):
    if not values:
        return 0.0
    values = sorted(values)
    if len(values) == 1:
        return values[0]
    pos = (len(values) - 1) * q
    lo = math.floor(pos)
    hi = math.ceil(pos)
    if lo == hi:
        return values[lo]
    return values[lo] * (hi - pos) + values[hi] * (pos - lo)

with open(dst, "w", newline="") as f:
    w = csv.writer(f)
    w.writerow(["case","stage","samples","avg_ms","p50_ms","p90_ms","p95_ms","p99_ms","max_ms"])
    for (case, stage), values in sorted(by.items()):
        w.writerow([
            case, stage, len(values),
            f"{statistics.fmean(values):.6f}",
            f"{pct(values, 0.50):.6f}",
            f"{pct(values, 0.90):.6f}",
            f"{pct(values, 0.95):.6f}",
            f"{pct(values, 0.99):.6f}",
            f"{max(values):.6f}",
        ])
PY

if [[ "$keep_remote" -eq 0 ]]; then
  "${ssh_base[@]}" "rm -rf $(printf '%q' "$remote_dir")"
fi

echo "archive=$local_dir"
echo "summary=$local_dir/summary_by_case_stage.csv"
echo "samples=$local_dir/remote/combined_samples.csv"
