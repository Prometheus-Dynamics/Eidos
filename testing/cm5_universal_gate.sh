#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage:
  testing/cm5_universal_gate.sh [options]

Runs the CM5 universal ArUco gate against both the robot video and every still
listed in the remote still manifest. Stills are included in the combined timing
distribution because they are live-frame failure cases, not separate offline
fixtures.

Options:
  --host HOST             SSH host. Defaults to root@172.31.250.1.
  --base DIR              Remote Eidos data directory.
                          Defaults to /var/lib/helios/eidos-opencv-neon/eidos.
  --bin PATH              Remote detector binary. Defaults to BASE/bin/video_aruco_component_prefilter.
  --out-dir DIR           Remote output directory. Defaults to BASE/metrics/cm5_universal_gate_TIMESTAMP.
  --rayon-threads N       RAYON_NUM_THREADS and detector profile thread count expectation. Defaults to 2.
  --profile NAME          Detector profile. Defaults to cm5-universal-3000.
  --robot-dictionary D    Robot video dictionary. Defaults to apriltag36h11.
  --still-dictionary D    Still image dictionary. Defaults to apriltag16h5.
  --timing-avg-us N       Per-scope average timing limit. Defaults to 1500.
  --timing-p50-us N       Per-scope P50 timing limit. Defaults to 1000.
  --timing-p95-us N       Per-scope P95 timing limit. Defaults to 1500.
  --robot-min-detections N
                          Minimum robot-video detections. Defaults to 3000.
  --allow-still-failures N
                          Allowed still expected-count failures. Defaults to 0.
  --detector-arg ARG      Extra detector argument appended after --profile defaults.
                          Repeat for multiple args. Use this for experiments only.
  --deep                  Also write diagnostic deep timing reports for the slowest stills.
  --deep-count N          Number of slowest stills to deep-time when --deep is set. Defaults to 8.
  --no-fail               Print the gate report but exit 0 even if limits fail.
  -h, --help              Show this help.
USAGE
}

host="root@172.31.250.1"
base="/var/lib/helios/eidos-opencv-neon/eidos"
remote_bin=""
out_dir=""
rayon_threads="2"
profile="cm5-universal-3000"
robot_dictionary="apriltag36h11"
still_dictionary="apriltag16h5"
timing_avg_us="1500"
timing_p50_us="1000"
timing_p95_us="1500"
robot_min_detections="3000"
allow_still_failures="0"
extra_detector_args=()
deep="0"
deep_count="8"
fail_on_gate="1"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --host) host="$2"; shift 2 ;;
    --base) base="$2"; shift 2 ;;
    --bin) remote_bin="$2"; shift 2 ;;
    --out-dir) out_dir="$2"; shift 2 ;;
    --rayon-threads) rayon_threads="$2"; shift 2 ;;
    --profile) profile="$2"; shift 2 ;;
    --robot-dictionary) robot_dictionary="$2"; shift 2 ;;
    --still-dictionary) still_dictionary="$2"; shift 2 ;;
    --timing-avg-us) timing_avg_us="$2"; shift 2 ;;
    --timing-p50-us) timing_p50_us="$2"; shift 2 ;;
    --timing-p95-us) timing_p95_us="$2"; shift 2 ;;
    --robot-min-detections) robot_min_detections="$2"; shift 2 ;;
    --allow-still-failures) allow_still_failures="$2"; shift 2 ;;
    --detector-arg) extra_detector_args+=("$2"); shift 2 ;;
    --deep) deep="1"; shift ;;
    --deep-count) deep_count="$2"; shift 2 ;;
    --no-fail) fail_on_gate="0"; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

if [[ -z "$remote_bin" ]]; then
  remote_bin="$base/bin/video_aruco_component_prefilter"
fi
if [[ -z "$out_dir" ]]; then
  out_dir="$base/metrics/cm5_universal_gate_$(date +%Y%m%d_%H%M%S)"
fi

ssh_opts=(
  -o ConnectTimeout=10
  -o PreferredAuthentications=password
  -o PubkeyAuthentication=no
  -o StrictHostKeyChecking=no
  -o UserKnownHostsFile=/tmp/eidos_cm5_known_hosts
)

remote_script=$(cat <<'SH'
set -eu
mkdir -p "$OUT"
STILLS="$BASE/stills"
ROBOT_RAW="$BASE/input/recording_7d7ca24f_1280x800_gray.raw"

run_detector() {
  if [ -n "${EXTRA_ARGS:-}" ]; then
    # Extra args are an internal benchmark convenience and intentionally split
    # into argv words here so profile defaults can be overridden at the end.
    # shellcheck disable=SC2086
    env RAYON_NUM_THREADS="$RAYON_THREADS" "$BIN" "$@" $EXTRA_ARGS
  else
    env RAYON_NUM_THREADS="$RAYON_THREADS" "$BIN" "$@"
  fi
}

run_detector \
  --raw-gray "$ROBOT_RAW" \
  --width 1280 --height 800 \
  --dictionary "$ROBOT_DICTIONARY" \
  --profile "$PROFILE" \
  --total-only \
  --csv "$OUT/robot_total.csv" \
  --detections-csv "$OUT/robot_det.csv" \
  --out "$OUT/robot.md" \
  --require-production-comparable >/dev/null

echo label,group,width,height,expected_min,expected_max,got,status,total_us > "$OUT/stills_summary.csv"
first=1
while IFS=, read -r label group width height expected_min expected_max raw source; do
  if [ "$first" = 1 ]; then first=0; continue; fi
  total_csv="$OUT/${label}_total.csv"
  det_csv="$OUT/${label}_det.csv"
  run_detector \
    --raw-gray "$STILLS/$raw" \
    --width "$width" --height "$height" \
    --dictionary "$STILL_DICTIONARY" \
    --profile "$PROFILE" \
    --total-only \
    --csv "$total_csv" \
    --detections-csv "$det_csv" \
    --require-production-comparable >/dev/null
  total_us=$(awk -F, 'NR==2 {print $2}' "$total_csv")
  got=$(awk -F, 'NR==2 {print $2}' "$det_csv")
  status=OK
  if [ "$got" -lt "$expected_min" ]; then status=LOW; fi
  if [ "$got" -gt "$expected_max" ]; then status=HIGH; fi
  echo "$label,$group,$width,$height,$expected_min,$expected_max,$got,$status,$total_us" >> "$OUT/stills_summary.csv"
done < "$STILLS/manifest.csv"

echo source,label,total_us,det_count,status > "$OUT/combined_times.csv"
awk -F, 'NR>1 {print "robot," $1 "," $2 "," $3 ",OK"}' "$OUT/robot_total.csv" >> "$OUT/combined_times.csv"
awk -F, 'NR>1 {print "still," $1 "," $9 "," $7 "," $8}' "$OUT/stills_summary.csv" >> "$OUT/combined_times.csv"

awk -F, -v max_avg_us="$TIMING_AVG_US" -v max_p50_us="$TIMING_P50_US" -v max_p95_us="$TIMING_P95_US" -v robot_min="$ROBOT_MIN_DETECTIONS" -v allow_still_failures="$ALLOW_STILL_FAILURES" -v status_path="$OUT/gate_status" '
function ceil(x){return int(x)==x ? x : int(x)+1}
function pct(values, count, p){return values[ceil(count*p)]}
function fmt(us){return sprintf("%.3f ms", us/1000.0)}
function passfail(ok){return ok ? "PASS" : "FAIL"}
function sort(values, count,    i,j,t){for(i=1;i<=count;i++) for(j=i+1;j<=count;j++) if(values[j]<values[i]){t=values[i];values[i]=values[j];values[j]=t}}
NR>1 {
  n++; us[n]=$3; sum+=$3
  if ($1=="robot") {
    rn++; rus[rn]=$3; rsum+=$3; rdet+=$4
  } else {
    sn++; sus[sn]=$3; ssum+=$3
    if ($5=="OK") sok++; else if ($5=="LOW") slow++; else if ($5=="HIGH") shigh++
  }
}
END {
  sort(us,n); sort(rus,rn); sort(sus,sn)
  max_avg_us += 0
  max_p50_us += 0
  max_p95_us += 0
  robot_min += 0
  allow_still_failures += 0
  cavg=sum/n; ravg=rsum/rn; savg=ssum/sn
  cp50=pct(us,n,.50)+0; cp95=pct(us,n,.95)+0
  rp50=pct(rus,rn,.50)+0; rp95=pct(rus,rn,.95)+0
  sp50=pct(sus,sn,.50)+0; sp95=pct(sus,sn,.95)+0
  still_failures=slow+shigh
  wavg=(ravg > savg ? ravg : savg)
  wp50=(rp50 > sp50 ? rp50 : sp50)
  wp95=(rp95 > sp95 ? rp95 : sp95)
  combined_timing_ok=(cavg <= max_avg_us && cp50 <= max_p50_us && cp95 <= max_p95_us)
  robot_timing_ok=(ravg <= max_avg_us && rp50 <= max_p50_us && rp95 <= max_p95_us)
  still_timing_ok=(savg <= max_avg_us && sp50 <= max_p50_us && sp95 <= max_p95_us)
  universal_timing_ok=(wavg <= max_avg_us && wp50 <= max_p50_us && wp95 <= max_p95_us)
  robot_quality_ok=(rdet >= robot_min)
  still_quality_ok=(still_failures <= allow_still_failures)
  all_ok=(universal_timing_ok && combined_timing_ok && robot_timing_ok && still_timing_ok && robot_quality_ok && still_quality_ok)
  printf "# CM5 Universal Gate\n\n"
  printf "- combined frames: %d\n", n
  printf "- robot frames: %d\n", rn
  printf "- robot detections: %d\n", rdet
  printf "- still frames: %d\n", sn
  printf "- still quality OK/LOW/HIGH: %d/%d/%d\n\n", sok, slow, shigh
  printf "## Gate Status\n\n"
  printf "| Check | Requirement | Value | Status |\n"
  printf "| --- | ---: | ---: | --- |\n"
  printf "| robot detections | >= %d | %d | %s |\n", robot_min, rdet, passfail(robot_quality_ok)
  printf "| still count failures | <= %d | %d | %s |\n", allow_still_failures, still_failures, passfail(still_quality_ok)
  printf "| universal avg | <= %s | %s | %s |\n", fmt(max_avg_us), fmt(wavg), passfail(wavg <= max_avg_us)
  printf "| universal P50 | <= %s | %s | %s |\n", fmt(max_p50_us), fmt(wp50), passfail(wp50 <= max_p50_us)
  printf "| universal P95 | <= %s | %s | %s |\n", fmt(max_p95_us), fmt(wp95), passfail(wp95 <= max_p95_us)
  printf "| combined avg | <= %s | %s | %s |\n", fmt(max_avg_us), fmt(cavg), passfail(cavg <= max_avg_us)
  printf "| combined P50 | <= %s | %s | %s |\n", fmt(max_p50_us), fmt(cp50), passfail(cp50 <= max_p50_us)
  printf "| combined P95 | <= %s | %s | %s |\n", fmt(max_p95_us), fmt(cp95), passfail(cp95 <= max_p95_us)
  printf "| robot avg | <= %s | %s | %s |\n", fmt(max_avg_us), fmt(ravg), passfail(ravg <= max_avg_us)
  printf "| robot P50 | <= %s | %s | %s |\n", fmt(max_p50_us), fmt(rp50), passfail(rp50 <= max_p50_us)
  printf "| robot P95 | <= %s | %s | %s |\n", fmt(max_p95_us), fmt(rp95), passfail(rp95 <= max_p95_us)
  printf "| stills avg | <= %s | %s | %s |\n", fmt(max_avg_us), fmt(savg), passfail(savg <= max_avg_us)
  printf "| stills P50 | <= %s | %s | %s |\n", fmt(max_p50_us), fmt(sp50), passfail(sp50 <= max_p50_us)
  printf "| stills P95 | <= %s | %s | %s |\n\n", fmt(max_p95_us), fmt(sp95), passfail(sp95 <= max_p95_us)
  printf "| Scope | Avg | P50 | P90 | P95 | P99 | Max |\n"
  printf "| --- | ---: | ---: | ---: | ---: | ---: | ---: |\n"
  printf "| combined | %s | %s | %s | %s | %s | %s |\n", fmt(cavg), fmt(pct(us,n,.50)), fmt(pct(us,n,.90)), fmt(pct(us,n,.95)), fmt(pct(us,n,.99)), fmt(us[n])
  printf "| robot | %s | %s | %s | %s | %s | %s |\n", fmt(ravg), fmt(pct(rus,rn,.50)), fmt(pct(rus,rn,.90)), fmt(pct(rus,rn,.95)), fmt(pct(rus,rn,.99)), fmt(rus[rn])
  printf "| stills | %s | %s | %s | %s | %s | %s |\n\n", fmt(savg), fmt(pct(sus,sn,.50)), fmt(pct(sus,sn,.90)), fmt(pct(sus,sn,.95)), fmt(pct(sus,sn,.99)), fmt(sus[sn])
  print (all_ok ? "PASS" : "FAIL") > status_path
}' "$OUT/combined_times.csv" > "$OUT/summary.md"

{
  printf "\n## Slowest Stills\n\n"
  printf "| Label | Group | Size | Expected | Got | Status | Total |\n"
  printf "| --- | --- | ---: | ---: | ---: | --- | ---: |\n"
  sort -t, -k9,9nr "$OUT/stills_summary.csv" \
    | awk -F, 'NR<=12 {printf "| %s | %s | %sx%s | %s-%s | %s | %s | %.3f ms |\n", $1,$2,$3,$4,$5,$6,$7,$8,$9/1000.0}'
  printf "\n## Still Quality Failures\n\n"
  printf "| Label | Group | Size | Expected | Got | Status | Total |\n"
  printf "| --- | --- | ---: | ---: | ---: | --- | ---: |\n"
  awk -F, 'NR>1 && $8!="OK" {printf "| %s | %s | %sx%s | %s-%s | %s | %s | %.3f ms |\n", $1,$2,$3,$4,$5,$6,$7,$8,$9/1000.0}' "$OUT/stills_summary.csv"
} >> "$OUT/summary.md"

if [ "$DEEP" = 1 ]; then
  deep_dir="$OUT/deep_stills"
  mkdir -p "$deep_dir"
  run_detector \
    --raw-gray "$ROBOT_RAW" \
    --width 1280 --height 800 \
    --dictionary "$ROBOT_DICTIONARY" \
    --profile "$PROFILE" \
    --total-only --total-stage-timing --total-deep-stage-timing \
    --csv "$OUT/robot_deep_total.csv" \
    --detections-csv "$OUT/robot_deep_det.csv" \
    --out "$OUT/robot_deep.md" >/dev/null
  sort -t, -k9,9nr "$OUT/stills_summary.csv" | head -n "$DEEP_COUNT" | while IFS=, read -r label group width height expected_min expected_max got status total_us; do
    row=$(awk -F, -v want="$label" 'NR>1 && $1==want {print; exit}' "$STILLS/manifest.csv")
    [ -n "$row" ] || continue
    IFS=, read -r _label _group _width _height _expected_min _expected_max raw _source <<EOF
$row
EOF
    run_detector \
      --raw-gray "$STILLS/$raw" \
      --width "$width" --height "$height" \
      --dictionary "$STILL_DICTIONARY" \
      --profile "$PROFILE" \
      --total-only --total-stage-timing --total-deep-stage-timing \
      --csv "$deep_dir/${label}_total.csv" \
      --detections-csv "$deep_dir/${label}_det.csv" \
      --out "$deep_dir/${label}.md" >/dev/null
  done
fi

cat "$OUT/summary.md"
echo "outdir=$OUT"
if [ "$FAIL_ON_GATE" = 1 ] && [ "$(cat "$OUT/gate_status")" != "PASS" ]; then
  exit 1
fi
SH
)

sshpass -p root ssh "${ssh_opts[@]}" "$host" \
  "BASE=$(printf '%q' "$base") BIN=$(printf '%q' "$remote_bin") OUT=$(printf '%q' "$out_dir") RAYON_THREADS=$(printf '%q' "$rayon_threads") PROFILE=$(printf '%q' "$profile") ROBOT_DICTIONARY=$(printf '%q' "$robot_dictionary") STILL_DICTIONARY=$(printf '%q' "$still_dictionary") TIMING_AVG_US=$(printf '%q' "$timing_avg_us") TIMING_P50_US=$(printf '%q' "$timing_p50_us") TIMING_P95_US=$(printf '%q' "$timing_p95_us") ROBOT_MIN_DETECTIONS=$(printf '%q' "$robot_min_detections") ALLOW_STILL_FAILURES=$(printf '%q' "$allow_still_failures") EXTRA_ARGS=$(printf '%q' "${extra_detector_args[*]}") DEEP=$(printf '%q' "$deep") DEEP_COUNT=$(printf '%q' "$deep_count") FAIL_ON_GATE=$(printf '%q' "$fail_on_gate") sh -s" <<<"$remote_script"
