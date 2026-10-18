#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

host="${EIDOS_AARCH64_HOST:-}"
password="${EIDOS_AARCH64_PASS:-root}"
raw_input="${EIDOS_AARCH64_VIDEO_RAW:?set EIDOS_AARCH64_VIDEO_RAW to the recorded test video (raw gray) on this host}"
remote_bin="${EIDOS_AARCH64_VIDEO_BIN:-/tmp/eidos_detect_raw_stream_current}"
threads="${RAYON_NUM_THREADS:-2}"
features="${EIDOS_AARCH64_FEATURES:-rayon,neon}"
out_root="${EIDOS_AARCH64_VIDEO_OUT:-metrics/aarch64-video-secondary-runs}"
build=1
allow_fail=0
repeats=3
max_p95_ms=1.5
family_matrix=1
detector_env=()
family_grid_report=0
matrix_families=(apriltag16h5 apriltag25h9 apriltag36h10 aruco4x4_50)

while [[ $# -gt 0 ]]; do
  case "$1" in
    --host) host="$2"; shift 2 ;;
    --pass) password="$2"; shift 2 ;;
    --raw-input) raw_input="$2"; shift 2 ;;
    --remote-bin) remote_bin="$2"; shift 2 ;;
    --threads) threads="$2"; shift 2 ;;
    --repeats) repeats="$2"; shift 2 ;;
    --max-p95-ms) max_p95_ms="$2"; shift 2 ;;
    --skip-family-matrix) family_matrix=0; shift ;;
    --env)
      [[ $# -ge 2 ]] || { echo "missing value for --env" >&2; exit 2; }
      [[ "$2" =~ ^[A-Za-z_][A-Za-z0-9_]*=.*$ ]] || {
        echo "invalid --env assignment: $2" >&2
        exit 2
      }
      detector_env+=("$2")
      shift 2
      ;;
    --family-grid-report) family_grid_report=1; shift ;;
    --matrix-families)
      [[ $# -ge 2 ]] || { echo "missing value for --matrix-families" >&2; exit 2; }
      IFS=',' read -r -a matrix_families <<< "$2"
      shift 2
      ;;
    --out) out_root="$2"; shift 2 ;;
    --no-build) build=0; shift ;;
    --allow-fail) allow_fail=1; shift ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

fixture="fixtures/benchmarks/recording_7d7ca24f.json"
raw_sha="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["raw_gray_sha256"])' "$fixture")"
raw_bytes="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["raw_gray_bytes"])' "$fixture")"
frames="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["frames"])' "$fixture")"
width="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["width"])' "$fixture")"
height="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["height"])' "$fixture")"
dictionary="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["dictionary"])' "$fixture")"
reference_detections="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["accepted_reference"]["detections"])' "$fixture")"
reference_detection_frames="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["accepted_reference"]["detection_frames"])' "$fixture")"
reference_max_per_frame="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["accepted_reference"]["max_detections_per_frame"])' "$fixture")"
reference_detection_sha="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["accepted_reference"]["detections_csv_sha256"])' "$fixture")"
remote_detector_env="RAYON_NUM_THREADS=$threads"
for assignment in "${detector_env[@]}"; do
  printf -v quoted_assignment '%q' "$assignment"
  remote_detector_env+=" $quoted_assignment"
done
runner_extra=()
[[ "$family_grid_report" -eq 1 ]] && runner_extra+=(--family-grid-report)
remote_runner_extra=""
if [[ ${#runner_extra[@]} -gt 0 ]]; then
  printf -v remote_runner_extra ' %q' "${runner_extra[@]}"
fi

binary="target/aarch64-unknown-linux-gnu/release/eidos_detect_raw_stream"
if [[ "$build" -eq 1 ]]; then
  RUSTFLAGS="${RUSTFLAGS:--C target-cpu=cortex-a76}" \
    cross build --release --target aarch64-unknown-linux-gnu \
      -p eidos-examples --bin eidos_detect_raw_stream --features "$features"
fi
[[ -x "$binary" ]] || { echo "missing binary: $binary" >&2; exit 1; }

ssh_opts=(-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR)
[[ -n "${host}" ]] || { echo "error: no board: pass --host USER@HOST or set EIDOS_AARCH64_HOST" >&2; exit 2; }
ssh_cmd=(ssh "${ssh_opts[@]}" "$host")
scp_cmd=(scp -O "${ssh_opts[@]}")
if [[ -n "$password" ]]; then
  ssh_cmd=(sshpass -p "$password" ssh "${ssh_opts[@]}" "$host")
  scp_cmd=(sshpass -p "$password" scp -O "${ssh_opts[@]}")
fi

remote_size="$("${ssh_cmd[@]}" "wc -c < '$raw_input'")"
remote_sha="$("${ssh_cmd[@]}" "sha256sum '$raw_input' | cut -d' ' -f1")"
[[ "$remote_size" == "$raw_bytes" ]] || { echo "video fixture size mismatch" >&2; exit 1; }
[[ "$remote_sha" == "$raw_sha" ]] || { echo "video fixture hash mismatch" >&2; exit 1; }

"${scp_cmd[@]}" "$binary" "$host:$remote_bin"
local_bin_sha="$(sha256sum "$binary" | cut -d' ' -f1)"
remote_bin_sha="$("${ssh_cmd[@]}" "sha256sum '$remote_bin' | cut -d' ' -f1")"
[[ "$local_bin_sha" == "$remote_bin_sha" ]] || { echo "binary hash mismatch" >&2; exit 1; }

run_id="$(date -u +%Y%m%dT%H%M%SZ)_${local_bin_sha:0:12}"
run_dir="$out_root/$run_id"
mkdir -p "$run_dir"
cp "$fixture" "$run_dir/fixture.json"
cp "$binary" "$run_dir/eidos_detect_raw_stream"
printf 'trial,detections,detection_frames,max_per_frame,payload_match,p50_ms,p95_ms,qualified\n' > "$run_dir/overview.csv"

suite_qualified=1
for ((trial = 1; trial <= repeats; trial++)); do
  trial_dir="$run_dir/trial_$trial"
  remote_out="/tmp/eidos_video_secondary_${run_id}_$trial"
  mkdir -p "$trial_dir"
  "${ssh_cmd[@]}" "rm -rf '$remote_out'; mkdir -p '$remote_out'; env $remote_detector_env '$remote_bin' --input '$raw_input' --width '$width' --height '$height' --dictionary '$dictionary' --output-dir '$remote_out'$remote_runner_extra"
  "${ssh_cmd[@]}" "tar -C '$remote_out' -cf - ." | tar -C "$trial_dir" -xf -
  "${ssh_cmd[@]}" "rm -rf '$remote_out'"

  reported_dictionary="$(sed -n 's/^dictionary=//p' "$trial_dir/run_summary.txt")"
  [[ "$reported_dictionary" == "$dictionary" ]] || {
    echo "trial $trial dictionary mismatch: expected $dictionary, got $reported_dictionary" >&2
    exit 1
  }
  python3 tools/summarize_detector_stream.py "$trial_dir" \
    --expected-frames "$frames" --reference-detections "$reference_detections" \
    --reference-detection-frames "$reference_detection_frames" \
    --reference-max-per-frame "$reference_max_per_frame" \
    --reference-sha256 "$reference_detection_sha" \
    | tee "$trial_dir/SUMMARY.txt"
  read -r detections detection_frames max_per_frame payload_match exact_match p50_ms p95_ms < <(
    python3 -c 'import json,sys; s=json.load(open(sys.argv[1])); w=s["timing"]["wall"]; print(s["detections"],s["detection_frames"],s["max_detections_per_frame"],int(s["payload_match"]),int(s["exact_match"]),w["p50_ms"],w["p95_ms"])' "$trial_dir/summary.json"
  )
  qualified="$(python3 -c 'import sys; print(int(int(sys.argv[1]) == 1 and float(sys.argv[2]) < float(sys.argv[3])))' "$exact_match" "$p95_ms" "$max_p95_ms")"
  [[ "$qualified" -eq 1 ]] || suite_qualified=0
  printf '%s,%s,%s,%s,%s,%.6f,%.6f,%s\n' \
    "$trial" "$detections" "$detection_frames" "$max_per_frame" "$payload_match" "$p50_ms" "$p95_ms" "$qualified" \
    >> "$run_dir/overview.csv"
done

if [[ "$family_matrix" -eq 1 ]]; then
  printf 'dictionary,detections,detection_frames,max_per_frame,qualified\n' > "$run_dir/family_matrix.csv"
  for wrong_dictionary in "${matrix_families[@]}"; do
    matrix_dir="$run_dir/wrong_family_$wrong_dictionary"
    remote_out="/tmp/eidos_video_family_${run_id}_$wrong_dictionary"
    mkdir -p "$matrix_dir"
    "${ssh_cmd[@]}" "rm -rf '$remote_out'; mkdir -p '$remote_out'; env $remote_detector_env '$remote_bin' --input '$raw_input' --width '$width' --height '$height' --dictionary '$wrong_dictionary' --output-dir '$remote_out'$remote_runner_extra"
    "${ssh_cmd[@]}" "tar -C '$remote_out' -cf - ." | tar -C "$matrix_dir" -xf -
    "${ssh_cmd[@]}" "rm -rf '$remote_out'"
    reported_dictionary="$(sed -n 's/^dictionary=//p' "$matrix_dir/run_summary.txt")"
    [[ "$reported_dictionary" == "$wrong_dictionary" ]] || {
      echo "family matrix mismatch: requested $wrong_dictionary, got $reported_dictionary" >&2
      exit 1
    }
    python3 tools/summarize_detector_stream.py "$matrix_dir" \
      --expected-frames "$frames" --reference-detections 0 \
      > "$matrix_dir/SUMMARY.txt"
    read -r detections detection_frames max_per_frame < <(
      python3 -c 'import json,sys; s=json.load(open(sys.argv[1])); print(s["detections"],s["detection_frames"],s["max_detections_per_frame"])' "$matrix_dir/summary.json"
    )
    qualified=0
    [[ "$detections" -eq 0 ]] && qualified=1
    [[ "$qualified" -eq 1 ]] || suite_qualified=0
    printf '%s,%s,%s,%s,%s\n' \
      "$wrong_dictionary" "$detections" "$detection_frames" "$max_per_frame" "$qualified" \
      >> "$run_dir/family_matrix.csv"
  done
fi

printf '%s  %s\n' "$raw_sha" "$raw_input" > "$run_dir/input.sha256"
printf '%s  %s\n' "$local_bin_sha" "eidos_detect_raw_stream" > "$run_dir/binary.sha256"
printf 'features=%s\nrayon_threads=%s\n' "$features" "$threads" > "$run_dir/build_config.txt"

if [[ "$suite_qualified" -ne 1 && "$allow_fail" -ne 1 ]]; then
  echo "video suite missed the exact V651 payload or <$max_p95_ms ms p95" >&2
  exit 1
fi

echo "saved=$run_dir"
