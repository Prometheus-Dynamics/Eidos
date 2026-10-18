#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$repo_root/scripts/aarch64-one-pass-detector-test.sh" "$@"

video_args=()
args=("$@")
for ((index = 0; index < ${#args[@]}; index++)); do
  case "${args[$index]}" in
    --host|--pass|--threads|--repeats)
      video_args+=("${args[$index]}" "${args[$((index + 1))]}")
      index=$((index + 1))
      ;;
    --allow-fail)
      video_args+=(--allow-fail)
      ;;
  esac
done
"$repo_root/scripts/aarch64-video-secondary-test.sh" "${video_args[@]}"
