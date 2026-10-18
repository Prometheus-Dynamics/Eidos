#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
usage: scripts/aarch64-one-pass-detector-test.sh [options] [-- harness-options...]

One command for trusted aarch64 board detector testing.

This script:
  1. cross-builds the current aarch64/neon eidos_detect_image binary
  2. uploads that exact binary to the aarch64 board
  3. verifies the remote binary sha256 matches the local binary sha256
  4. runs the selected detector cases over the aarch64 board still-image manifest
  5. pulls all timing, detection, hash, binary, source, git, device, and log
     artifacts back into a local metrics/aarch64-fastedge-runs/<run_id> folder

Defaults:
  host:        required: --host USER@HOST or $EIDOS_AARCH64_HOST
  password:    root
  remote data: $EIDOS_AARCH64_ROOT (required, the stills directory on the board)
  threads:     2
  preset:      current
  repeats:     3
  output:      metrics/aarch64-fastedge-runs/<run_id>

Common options:
  --current             Run the current detector path. Default.
  --speed               Run the speed-candidate preset.
  --case NAME:ENV       Run an explicit case. May be repeated.
  --extra-case NAME:ENV Add a case after the selected preset. May be repeated.
  --repeats N           Repeat each case N times. Default: 3.
  --threads N           Set RAYON_NUM_THREADS. Default: 2.
  --sheet               Save detections_sheet.png for each case.
  --overlays            Save per-frame detection overlays.
  --mask-images         Save black/white CC-run mask images.
  --trace-profile       Save per-ROI compact trace profile CSVs.
  --candidate-features  Save candidate quad feature CSV for gate analysis.
  --cell-features       Save per-frame 8x8 cell feature CSV for gate analysis.
  --component-features  Save component/root feature CSV for gate analysis.
  --baseline PATH       Compare detections to a local detections_all.csv.
  --no-baseline         Disable baseline comparison.
  --host USER@HOST      Override aarch64 board ssh target.
  --pass PASS           Override sshpass password. Empty uses plain ssh.
  --remote-root DIR     Override remote still-suite folder containing manifest.csv.
  --remote-bin PATH     Override remote binary install path.
  --mask-dir DIR        Upload local masks and pass them to detector --mask-dir.
  --out DIR             Override local archive root.
  --no-build            Reuse the existing local cross-built binary.
  --no-upload           Do not upload; still verify the remote binary hash.
  --allow-fail          Archive failed cases instead of returning a failing exit.
  --keep-remote         Leave the remote temp directory on the aarch64 board.
  --preset NAME         Pass harness preset: current, speed, legacy, none.
  --help                Show this help.

Everything after "--" is passed through to scripts/aarch64-fastedge-run.sh.

Examples:
  scripts/aarch64-one-pass-detector-test.sh
  scripts/aarch64-one-pass-detector-test.sh --sheet --overlays
  scripts/aarch64-one-pass-detector-test.sh --speed --repeats 3
  scripts/aarch64-one-pass-detector-test.sh --case 'trial:FASTEDGE_LIVE_TRACE_DYNAMIC_WORK_ORDER=1'
  scripts/aarch64-one-pass-detector-test.sh --sheet --overlays --trace-profile --repeats 3
  scripts/aarch64-one-pass-detector-test.sh -- --extra-case 'trial2:FASTEDGE_LIVE_PARALLEL_TRACE_TASKS=4'

The saved run folder contains SUMMARY.txt, MANIFEST.txt, build.log,
provenance.json, binary_info.txt, binary.sha256, remote_binary.sha256,
source_tree.sha256, source_files.sha256, archive_tree.sha256,
archive_files.sha256, git diffs, device_info.txt, dataset_info.txt,
dataset_files.sha256, overview.csv, stage_summary.csv, detections CSVs,
optional sheets/overlays, remote logs, the exact timed binary, and rerun.sh.
USAGE
}

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

harness="scripts/aarch64-fastedge-run.sh"
if [[ ! -x "$harness" ]]; then
  echo "missing executable harness: $harness" >&2
  exit 1
fi

preset=current
threads="${RAYON_NUM_THREADS:-2}"
repeats=3
args=()
custom_case=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --current)
      preset=current
      shift
      ;;
    --speed)
      preset=speed
      shift
      ;;
    --case)
      [[ $# -ge 2 ]] || { echo "missing value for --case" >&2; exit 2; }
      if [[ "$custom_case" -eq 0 ]]; then
        preset=none
        custom_case=1
      fi
      args+=(--case "$2")
      shift 2
      ;;
    --extra-case)
      [[ $# -ge 2 ]] || { echo "missing value for --extra-case" >&2; exit 2; }
      args+=(--extra-case "$2")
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
    --sheet)
      args+=(--sheet)
      shift
      ;;
    --overlays|--write-overlays)
      args+=(--write-overlays)
      shift
      ;;
    --mask-images|--write-mask-images)
      args+=(--write-mask-images)
      shift
      ;;
    --trace-profile)
      args+=(--trace-profile)
      shift
      ;;
    --candidate-features)
      args+=(--candidate-features)
      shift
      ;;
    --cell-features)
      args+=(--cell-features)
      shift
      ;;
    --component-features)
      args+=(--component-features)
      shift
      ;;
    --baseline)
      [[ $# -ge 2 ]] || { echo "missing value for --baseline" >&2; exit 2; }
      args+=(--baseline-csv "$2")
      shift 2
      ;;
    --no-baseline)
      args+=(--baseline-csv none)
      shift
      ;;
    --host|--pass|--remote-root|--remote-bin|--mask-dir|--out)
      [[ $# -ge 2 ]] || { echo "missing value for $1" >&2; exit 2; }
      args+=("$1" "$2")
      shift 2
      ;;
    --preset)
      [[ $# -ge 2 ]] || { echo "missing value for --preset" >&2; exit 2; }
      preset="$2"
      shift 2
      ;;
    --no-build|--no-upload|--allow-fail|--keep-remote)
      args+=("$1")
      shift
      ;;
    --help|-h)
      usage
      exit 0
      ;;
    --)
      shift
      args+=("$@")
      break
      ;;
    *)
      echo "unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

cmd_args=(--preset "$preset" --threads "$threads" --repeats "$repeats" "${args[@]}")

printf 'running:'
printf ' %q' "$harness" "${cmd_args[@]}"
printf '\n'

exec "$harness" "${cmd_args[@]}"
