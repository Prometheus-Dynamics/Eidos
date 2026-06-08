#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage:
  testing/cm5_universal_gate.sh [options]

Runs the CM5 universal ArUco gate against both the robot video and every still
listed in the remote still manifest. Stills are included in the combined timing
distribution because they are live-frame failure cases, not separate offline
fixtures. The remote gate takes an exclusive lock under BASE/metrics so two
timing runs cannot execute concurrently and contaminate each other.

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
  --still-manifest PATH   Remote still manifest path. Defaults to BASE/stills/manifest.csv.
  --timing-avg-us N       Per-scope average timing limit. Defaults to 1500.
  --timing-p50-us N       Per-scope P50 timing limit. Defaults to 1000.
  --timing-p95-us N       Per-scope P95 timing limit. Defaults to 1500.
  --robot-min-detections N
                          Minimum robot-video detections. Defaults to 3000.
  --allow-still-failures N
                          Allowed still expected-count failures. Defaults to 0.
  --chrt-priority N       Run detector through chrt -f N on the CM5. Use 0 to disable.
                          Defaults to 0.
  --detector-arg ARG      Extra detector argument appended after --profile defaults.
                          Repeat for multiple args. Use this for experiments only.
  --detector-env KEY=VAL  Extra detector environment variable. Repeat for diagnostics.
  --allow-diagnostic      Do not pass --require-production-comparable.
                          Use only for explicitly labeled diagnostic gates.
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
still_manifest=""
timing_avg_us="1500"
timing_p50_us="1000"
timing_p95_us="1500"
robot_min_detections="3000"
allow_still_failures="0"
chrt_priority="0"
extra_detector_args=()
extra_detector_env=()
deep="0"
deep_count="8"
fail_on_gate="1"
require_production_comparable="1"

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
    --still-manifest) still_manifest="$2"; shift 2 ;;
    --timing-avg-us) timing_avg_us="$2"; shift 2 ;;
    --timing-p50-us) timing_p50_us="$2"; shift 2 ;;
    --timing-p95-us) timing_p95_us="$2"; shift 2 ;;
    --robot-min-detections) robot_min_detections="$2"; shift 2 ;;
    --allow-still-failures) allow_still_failures="$2"; shift 2 ;;
    --chrt-priority) chrt_priority="$2"; shift 2 ;;
    --detector-arg) extra_detector_args+=("$2"); shift 2 ;;
    --detector-env) extra_detector_env+=("$2"); shift 2 ;;
    --allow-diagnostic) require_production_comparable="0"; shift ;;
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
run_date_utc="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

ssh_opts=(
  -o ConnectTimeout=10
  -o PreferredAuthentications=password
  -o PubkeyAuthentication=no
  -o StrictHostKeyChecking=no
  -o UserKnownHostsFile=/tmp/eidos_cm5_known_hosts
)

remote_script=$(cat <<'SH'
set -eu
LOCK_DIR="$BASE/metrics/.cm5_universal_gate.lock"
if ! mkdir "$LOCK_DIR" 2>/dev/null; then
  echo "CM5 universal gate is already running; timing would be invalid." >&2
  echo "lock: $LOCK_DIR" >&2
  if [ -f "$LOCK_DIR/info" ]; then
    echo "lock holder:" >&2
    sed 's/^/  /' "$LOCK_DIR/info" >&2
  fi
  exit 75
fi
cleanup_lock() {
  rm -rf "$LOCK_DIR"
}
trap cleanup_lock EXIT HUP INT TERM
mkdir -p "$OUT"
STILLS="$BASE/stills"
STILL_MANIFEST="${STILL_MANIFEST_PATH:-$STILLS/manifest.csv}"
ROBOT_RAW="$BASE/input/recording_7d7ca24f_1280x800_gray.raw"
RUN_DATE_UTC=${RUN_DATE_UTC:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}
BIN_SHA=$(sha256sum "$BIN" | awk '{print $1}')
case "$STILL_DICTIONARY" in
  apriltag16h5) STILL_DICTIONARY_MARKER_COUNT=30 ;;
  apriltag25h9) STILL_DICTIONARY_MARKER_COUNT=35 ;;
  *) STILL_DICTIONARY_MARKER_COUNT=0 ;;
esac
if [ -n "${EXTRA_ARGS:-}" ]; then
  DETECTOR_COMMAND="$BIN --profile $PROFILE $EXTRA_ARGS"
else
  DETECTOR_COMMAND="$BIN --profile $PROFILE"
fi
{
  echo "date_utc=$RUN_DATE_UTC"
  echo "pid=$$"
  echo "bin=$BIN"
  echo "sha256=$BIN_SHA"
  echo "profile=$PROFILE"
  echo "extra_env=${EXTRA_ENV:-}"
  echo "extra_args=${EXTRA_ARGS:-}"
  echo "require_production_comparable=$REQUIRE_PRODUCTION_COMPARABLE"
  echo "out=$OUT"
} > "$LOCK_DIR/info"

run_detector() {
  if [ -n "${EXTRA_ARGS:-}" ]; then
    # Extra args are an internal benchmark convenience and intentionally split
    # into argv words here so profile defaults can be overridden at the end.
    # shellcheck disable=SC2086
    if [ "$CHRT_PRIORITY" -gt 0 ] && command -v chrt >/dev/null 2>&1; then
      # shellcheck disable=SC2086
      chrt -f "$CHRT_PRIORITY" env RAYON_NUM_THREADS="$RAYON_THREADS" $EXTRA_ENV "$BIN" "$@" $EXTRA_ARGS
    else
      # shellcheck disable=SC2086
      env RAYON_NUM_THREADS="$RAYON_THREADS" $EXTRA_ENV "$BIN" "$@" $EXTRA_ARGS
    fi
  else
    if [ "$CHRT_PRIORITY" -gt 0 ] && command -v chrt >/dev/null 2>&1; then
      # shellcheck disable=SC2086
      chrt -f "$CHRT_PRIORITY" env RAYON_NUM_THREADS="$RAYON_THREADS" $EXTRA_ENV "$BIN" "$@"
    else
      # shellcheck disable=SC2086
      env RAYON_NUM_THREADS="$RAYON_THREADS" $EXTRA_ENV "$BIN" "$@"
    fi
  fi
}

if [ "$REQUIRE_PRODUCTION_COMPARABLE" = 1 ]; then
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
else
  run_detector \
    --raw-gray "$ROBOT_RAW" \
    --width 1280 --height 800 \
    --dictionary "$ROBOT_DICTIONARY" \
    --profile "$PROFILE" \
    --total-only \
    --csv "$OUT/robot_total.csv" \
    --detections-csv "$OUT/robot_det.csv" \
    --out "$OUT/robot.md" >/dev/null
fi

echo label,group,width,height,expected_min,expected_max,explicit_expected_ids,derived_expected_ids,got,unique_ids,duplicate_ids,same_region_duplicate_ids,repeated_distinct_ids,derived_missing_ids,derived_unexpected_ids,explicit_missing_ids,explicit_unexpected_ids,status,total_us > "$OUT/stills_summary.csv"
first=1
while IFS=, read -r label group width height expected_min expected_max raw source explicit_expected_ids; do
  if [ "$first" = 1 ]; then first=0; continue; fi
  total_csv="$OUT/${label}_total.csv"
  det_csv="$OUT/${label}_det.csv"
  if [ "$REQUIRE_PRODUCTION_COMPARABLE" = 1 ]; then
    run_detector \
      --raw-gray "$STILLS/$raw" \
      --width "$width" --height "$height" \
      --dictionary "$STILL_DICTIONARY" \
      --profile "$PROFILE" \
      --total-only \
      --csv "$total_csv" \
      --detections-csv "$det_csv" \
      --require-production-comparable >/dev/null
  else
    run_detector \
      --raw-gray "$STILLS/$raw" \
      --width "$width" --height "$height" \
      --dictionary "$STILL_DICTIONARY" \
      --profile "$PROFILE" \
      --total-only \
      --csv "$total_csv" \
      --detections-csv "$det_csv" >/dev/null
  fi
  total_us=$(awk -F, 'NR==2 {print $2}' "$total_csv")
  got=$(awk -F, 'NR==2 {print $2}' "$det_csv")
  ids=$(awk -F, 'NR==2 {print $3}' "$det_csv")
  corners=$(awk -F, 'NR==2 {print $6}' "$det_csv")
  id_stats=$(awk -v ids="$ids" -v corners="$corners" -v expected_min="$expected_min" -v expected_max="$expected_max" -v dict_marker_count="$STILL_DICTIONARY_MARKER_COUNT" -v explicit_expected_ids="${explicit_expected_ids:-}" '
    function overlap_over_min(a, b,    ix0,iy0,ix1,iy1,iw,ih,inter,area_a,area_b,min_area) {
      ix0 = bbox_x0[a] > bbox_x0[b] ? bbox_x0[a] : bbox_x0[b]
      iy0 = bbox_y0[a] > bbox_y0[b] ? bbox_y0[a] : bbox_y0[b]
      ix1 = bbox_x1[a] < bbox_x1[b] ? bbox_x1[a] : bbox_x1[b]
      iy1 = bbox_y1[a] < bbox_y1[b] ? bbox_y1[a] : bbox_y1[b]
      iw = ix1 - ix0
      ih = iy1 - iy0
      if (iw <= 0 || ih <= 0) return 0
      inter = iw * ih
      area_a = (bbox_x1[a] - bbox_x0[a]) * (bbox_y1[a] - bbox_y0[a])
      area_b = (bbox_x1[b] - bbox_x0[b]) * (bbox_y1[b] - bbox_y0[b])
      min_area = area_a < area_b ? area_a : area_b
      if (min_area <= 0) return 0
      return inter / min_area
    }
    BEGIN {
      derived_expected_ids = ""
      derived_missing = ""
      derived_unexpected = ""
      explicit_missing = ""
      explicit_unexpected = ""
      same_region_dups = ""
      repeated_distinct = ""
      exact_expected = (expected_min == expected_max && expected_max >= 20)
      effective_expected_max = expected_max
      if (exact_expected && dict_marker_count > 0 && effective_expected_max > dict_marker_count) {
        effective_expected_max = dict_marker_count
      }
      if (exact_expected) {
        for (id = 0; id < effective_expected_max; id++) {
          if (derived_expected_ids != "") derived_expected_ids = derived_expected_ids ";"
          derived_expected_ids = derived_expected_ids id
        }
      }
      explicit_count = split(explicit_expected_ids, explicit_parts, ";")
      if (explicit_expected_ids == "") {
        explicit_count = 0
      } else {
        for (i = 1; i <= explicit_count; i++) {
          if (explicit_parts[i] != "") explicit_set[explicit_parts[i]] = 1
        }
      }
      if (ids == "") {
        if (exact_expected) {
          derived_missing = derived_expected_ids
        }
        if (explicit_count > 0) {
          explicit_missing = explicit_expected_ids
        }
        print "0,,,," derived_expected_ids "," derived_missing ",," explicit_missing ","
        exit
      }
      n = split(ids, parts, ";")
      split(corners, quad_parts, ";")
      for (i = 1; i <= n; i++) {
        id = parts[i]
        if (id == "") continue
        if (!(id in seen)) {
          order[++unique] = id
        }
        seen[id]++
        det_id[i] = id
        split(quad_parts[i], pts, "|")
        for (p = 1; p <= 4; p++) {
          split(pts[p], xy, ":")
          x = xy[1] + 0
          y = xy[2] + 0
          if (p == 1 || x < bbox_x0[i]) bbox_x0[i] = x
          if (p == 1 || y < bbox_y0[i]) bbox_y0[i] = y
          if (p == 1 || x > bbox_x1[i]) bbox_x1[i] = x
          if (p == 1 || y > bbox_y1[i]) bbox_y1[i] = y
        }
      }
      for (i = 1; i <= unique; i++) {
        id = order[i]
        if (seen[id] > 1) {
          if (dups != "") dups = dups ";"
          dups = dups id
          same_region = 0
          for (a = 1; a <= n; a++) {
            if (det_id[a] != id) continue
            for (b = a + 1; b <= n; b++) {
              if (det_id[b] == id && overlap_over_min(a, b) >= 0.45) {
                same_region = 1
              }
            }
          }
          if (same_region) {
            if (same_region_dups != "") same_region_dups = same_region_dups ";"
            same_region_dups = same_region_dups id
          } else {
            if (repeated_distinct != "") repeated_distinct = repeated_distinct ";"
            repeated_distinct = repeated_distinct id
          }
        }
      }
      if (exact_expected) {
        for (id = 0; id < effective_expected_max; id++) {
          if (!(id in seen)) {
            if (derived_missing != "") derived_missing = derived_missing ";"
            derived_missing = derived_missing id
          }
        }
        for (i = 1; i <= unique; i++) {
          id = order[i]
          if ((id + 0) < 0 || (id + 0) >= effective_expected_max || id !~ /^[0-9]+$/) {
            if (derived_unexpected != "") derived_unexpected = derived_unexpected ";"
            derived_unexpected = derived_unexpected id
          }
        }
      }
      if (explicit_count > 0) {
        for (i = 1; i <= explicit_count; i++) {
          id = explicit_parts[i]
          if (id != "" && !(id in seen)) {
            if (explicit_missing != "") explicit_missing = explicit_missing ";"
            explicit_missing = explicit_missing id
          }
        }
        for (i = 1; i <= unique; i++) {
          id = order[i]
          if (!(id in explicit_set)) {
            if (explicit_unexpected != "") explicit_unexpected = explicit_unexpected ";"
            explicit_unexpected = explicit_unexpected id
          }
        }
      }
      print unique "," dups "," same_region_dups "," repeated_distinct "," derived_expected_ids "," derived_missing "," derived_unexpected "," explicit_missing "," explicit_unexpected
    }')
  unique_ids=${id_stats%%,*}
  rest=${id_stats#*,}
  duplicate_ids=${rest%%,*}
  rest=${rest#*,}
  same_region_duplicate_ids=${rest%%,*}
  rest=${rest#*,}
  repeated_distinct_ids=${rest%%,*}
  rest=${rest#*,}
  derived_expected_ids=${rest%%,*}
  rest=${rest#*,}
  derived_missing_ids=${rest%%,*}
  rest=${rest#*,}
  derived_unexpected_ids=${rest%%,*}
  rest=${rest#*,}
  explicit_missing_ids=${rest%%,*}
  explicit_unexpected_ids=${rest#*,}
  effective_expected_min="$expected_min"
  effective_expected_max="$expected_max"
  if [ "$expected_min" = "$expected_max" ] && [ "$expected_max" -ge 20 ] && [ "$STILL_DICTIONARY_MARKER_COUNT" -gt 0 ] && [ "$expected_max" -gt "$STILL_DICTIONARY_MARKER_COUNT" ]; then
    effective_expected_min="$STILL_DICTIONARY_MARKER_COUNT"
    effective_expected_max="$STILL_DICTIONARY_MARKER_COUNT"
  fi
  status=OK
  if [ "$got" -lt "$effective_expected_min" ]; then status=LOW; fi
  if [ "$got" -gt "$effective_expected_max" ]; then status=HIGH; fi
  if [ "$status" = OK ] && [ -n "$same_region_duplicate_ids" ]; then status=DUPLICATE; fi
  if [ "$status" = OK ] && [ "$unique_ids" -lt "$effective_expected_min" ]; then status=LOW_UNIQUE; fi
  # A repeated ID in a distinct visible region is not necessarily a detector
  # duplicate in arbitrary scenes. Only explicit expected IDs fail identity;
  # derived board-layout IDs are reported as diagnostics, not pass/fail truth.
  if [ "$status" = OK ] && [ -n "${explicit_expected_ids:-}" ] && { [ -n "$explicit_missing_ids" ] || [ -n "$explicit_unexpected_ids" ]; }; then status=ID_MISMATCH; fi
  echo "$label,$group,$width,$height,$expected_min,$expected_max,${explicit_expected_ids:-},$derived_expected_ids,$got,$unique_ids,$duplicate_ids,$same_region_duplicate_ids,$repeated_distinct_ids,$derived_missing_ids,$derived_unexpected_ids,$explicit_missing_ids,$explicit_unexpected_ids,$status,$total_us" >> "$OUT/stills_summary.csv"
done < "$STILL_MANIFEST"

echo source,label,total_us,det_count,status > "$OUT/combined_times.csv"
awk -F, 'NR>1 {print "robot," $1 "," $2 "," $3 ",OK"}' "$OUT/robot_total.csv" >> "$OUT/combined_times.csv"
awk -F, 'NR>1 {print "still," $1 "," $19 "," $9 "," $18}' "$OUT/stills_summary.csv" >> "$OUT/combined_times.csv"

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
    if ($5=="OK") sok++; else if ($5=="LOW") slow++; else if ($5=="HIGH") shigh++; else if ($5=="DUPLICATE") sdup++; else if ($5=="LOW_UNIQUE") slowunique++; else if ($5=="ID_MISMATCH") sidmismatch++; else sother++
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
  still_failures=slow+shigh+sdup+slowunique+sidmismatch+sother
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
  printf "## Workload Counts\n\n"
  printf "- combined frames: %d\n", n
  printf "- robot frames: %d\n", rn
  printf "- robot detections: %d\n", rdet
  printf "- still frames: %d\n", sn
  printf "- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/ID_MISMATCH/OTHER: %d/%d/%d/%d/%d/%d/%d\n\n", sok, slow, shigh, sdup, slowunique, sidmismatch, sother
  printf "## Gate Status\n\n"
  printf "| Check | Requirement | Value | Status |\n"
  printf "| --- | ---: | ---: | --- |\n"
  printf "| robot detections | >= %d | %d | %s |\n", robot_min, rdet, passfail(robot_quality_ok)
  printf "| still quality failures | <= %d | %d | %s |\n", allow_still_failures, still_failures, passfail(still_quality_ok)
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
}' "$OUT/combined_times.csv" > "$OUT/summary_body.md"

{
  printf "# CM5 Universal Gate\n\n"
  printf "## Provenance\n\n"
  printf "| Field | Value |\n"
  printf "| --- | --- |\n"
  printf "| date_utc | %s |\n" "$RUN_DATE_UTC"
  printf "| binary | %s |\n" "$BIN"
  printf "| sha256 | %s |\n" "$BIN_SHA"
  printf "| profile | %s |\n" "$PROFILE"
  printf "| extra_env | %s |\n" "${EXTRA_ENV:-}"
  printf "| extra_args | %s |\n" "${EXTRA_ARGS:-}"
  printf "| require_production_comparable | %s |\n" "$REQUIRE_PRODUCTION_COMPARABLE"
  printf "| command_shape | %s |\n" "$DETECTOR_COMMAND"
  printf "| robot_dataset | %s |\n" "$ROBOT_RAW"
  printf "| robot_dictionary | %s |\n" "$ROBOT_DICTIONARY"
  printf "| still_manifest | %s |\n" "$STILL_MANIFEST"
  printf "| still_dictionary | %s |\n" "$STILL_DICTIONARY"
  printf "| rayon_threads | %s |\n\n" "$RAYON_THREADS"
  cat "$OUT/summary_body.md"
  printf "\n## Slowest Video Frames\n\n"
  printf "| Frame | Total | Detections |\n"
  printf "| ---: | ---: | ---: |\n"
  sort -t, -k2,2nr "$OUT/robot_total.csv" \
    | awk -F, 'NR<=12 && $1!="frame" {printf "| %s | %.3f ms | %s |\n", $1,$2/1000.0,$3}'
  printf "\n## Slowest Stills\n\n"
  printf "| Label | Group | Size | Expected | Got | Unique | Duplicates | Same-region Dups | Repeated Distinct | Derived Missing | Derived Unexpected | Explicit Missing | Explicit Unexpected | Status | Total |\n"
  printf "| --- | --- | ---: | ---: | ---: | ---: | --- | --- | --- | --- | --- | --- | --- | --- | ---: |\n"
  sort -t, -k19,19nr "$OUT/stills_summary.csv" \
    | awk -F, '$1!="label" && shown<12 {shown++; printf "| %s | %s | %sx%s | %s-%s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %.3f ms |\n", $1,$2,$3,$4,$5,$6,$9,$10,($11=="" ? "-" : $11),($12=="" ? "-" : $12),($13=="" ? "-" : $13),($14=="" ? "-" : $14),($15=="" ? "-" : $15),($16=="" ? "-" : $16),($17=="" ? "-" : $17),$18,$19/1000.0}'
  printf "\n## Repeated Distinct IDs\n\n"
  printf "| Label | Group | Size | Got | Unique | Repeated Distinct | Status | Total |\n"
  printf "| --- | --- | ---: | ---: | ---: | --- | --- | ---: |\n"
  awk -F, 'NR>1 && $13!="" {printf "| %s | %s | %sx%s | %s | %s | %s | %s | %.3f ms |\n", $1,$2,$3,$4,$9,$10,$13,$18,$19/1000.0}' "$OUT/stills_summary.csv"
  printf "\n## Still Quality Failures\n\n"
  printf "| Label | Group | Size | Expected | Got | Unique | Duplicates | Same-region Dups | Repeated Distinct | Derived Missing | Derived Unexpected | Explicit Missing | Explicit Unexpected | Status | Total |\n"
  printf "| --- | --- | ---: | ---: | ---: | ---: | --- | --- | --- | --- | --- | --- | --- | --- | ---: |\n"
  awk -F, 'NR>1 && $18!="OK" {printf "| %s | %s | %sx%s | %s-%s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %.3f ms |\n", $1,$2,$3,$4,$5,$6,$9,$10,($11=="" ? "-" : $11),($12=="" ? "-" : $12),($13=="" ? "-" : $13),($14=="" ? "-" : $14),($15=="" ? "-" : $15),($16=="" ? "-" : $16),($17=="" ? "-" : $17),$18,$19/1000.0}' "$OUT/stills_summary.csv"
} > "$OUT/summary.md"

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
  sort -t, -k19,19nr "$OUT/stills_summary.csv" | awk -F, '$1!="label"' | head -n "$DEEP_COUNT" | while IFS=, read -r label group width height expected_min expected_max explicit_expected_ids derived_expected_ids got unique_ids duplicate_ids same_region_duplicate_ids repeated_distinct_ids derived_missing_ids derived_unexpected_ids explicit_missing_ids explicit_unexpected_ids status total_us; do
    row=$(awk -F, -v want="$label" 'NR>1 && $1==want {print; exit}' "$STILL_MANIFEST")
    [ -n "$row" ] || continue
    IFS=, read -r _label _group _width _height _expected_min _expected_max raw _source _explicit_expected_ids <<EOF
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
  "BASE=$(printf '%q' "$base") BIN=$(printf '%q' "$remote_bin") OUT=$(printf '%q' "$out_dir") RUN_DATE_UTC=$(printf '%q' "$run_date_utc") RAYON_THREADS=$(printf '%q' "$rayon_threads") PROFILE=$(printf '%q' "$profile") ROBOT_DICTIONARY=$(printf '%q' "$robot_dictionary") STILL_DICTIONARY=$(printf '%q' "$still_dictionary") STILL_MANIFEST_PATH=$(printf '%q' "$still_manifest") TIMING_AVG_US=$(printf '%q' "$timing_avg_us") TIMING_P50_US=$(printf '%q' "$timing_p50_us") TIMING_P95_US=$(printf '%q' "$timing_p95_us") ROBOT_MIN_DETECTIONS=$(printf '%q' "$robot_min_detections") ALLOW_STILL_FAILURES=$(printf '%q' "$allow_still_failures") CHRT_PRIORITY=$(printf '%q' "$chrt_priority") EXTRA_ENV=$(printf '%q' "${extra_detector_env[*]}") EXTRA_ARGS=$(printf '%q' "${extra_detector_args[*]}") DEEP=$(printf '%q' "$deep") DEEP_COUNT=$(printf '%q' "$deep_count") FAIL_ON_GATE=$(printf '%q' "$fail_on_gate") REQUIRE_PRODUCTION_COMPARABLE=$(printf '%q' "$require_production_comparable") sh -s" <<<"$remote_script"
