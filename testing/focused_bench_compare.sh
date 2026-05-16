#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage:
  testing/focused_bench_compare.sh --old DIR --new DIR --crates CRATES --operations OPS [options]

Runs a focused support-matrix benchmark into --new, then compares it with --old.

Options:
  --old DIR              Existing baseline metrics directory.
  --new DIR              Candidate metrics directory to create/update.
  --crates LIST          Comma-separated crate filter.
  --operations LIST      Comma-separated operation filter.
  --formats LIST         Optional comma-separated format filter.
  --path-kind LIST       Optional comma-separated path filter, e.g. native,derivedluma.
  --sizes LIST           Optional comma-separated sizes. Defaults to 1920x1080.
  --fixtures LIST        Optional comma-separated fixtures. Defaults to all fixture types.
  --iterations N         Iterations per row. Defaults to 30.
  --features LIST        Cargo features. Defaults to x86.
  --limit N              Report row limit. Defaults to 80.
  --allow-regressions    Write the comparison report but do not fail on regressions.
USAGE
}

old=""
new=""
crates=""
operations=""
formats=""
path_kind=""
sizes="1920x1080"
fixtures="gradient,random,sparse,dense,equal_rows,flat,camera_frame"
iterations="30"
features="x86"
limit="80"
fail_on_regressions="1"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --old) old="$2"; shift 2 ;;
    --new) new="$2"; shift 2 ;;
    --crates|--crate) crates="$2"; shift 2 ;;
    --operations|--operation|--ops|--op) operations="$2"; shift 2 ;;
    --formats|--format) formats="$2"; shift 2 ;;
    --path-kind|--path|--paths) path_kind="$2"; shift 2 ;;
    --sizes|--size) sizes="$2"; shift 2 ;;
    --fixtures|--fixture) fixtures="$2"; shift 2 ;;
    --iterations) iterations="$2"; shift 2 ;;
    --features) features="$2"; shift 2 ;;
    --limit) limit="$2"; shift 2 ;;
    --allow-regressions) fail_on_regressions="0"; shift ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

if [[ -z "$old" || -z "$new" || -z "$crates" || -z "$operations" ]]; then
  usage >&2
  exit 2
fi

bench_args=(
  --metrics-dir "$new"
  --crates "$crates"
  --operations "$operations"
  --sizes "$sizes"
  --fixtures "$fixtures"
  --iterations "$iterations"
)

if [[ -n "$formats" ]]; then
  bench_args+=(--formats "$formats")
fi

if [[ -n "$path_kind" ]]; then
  bench_args+=(--path-kind "$path_kind")
fi

cargo run -p eidos-benches --release --features "$features" --bin support_matrix -- "${bench_args[@]}"

compare_args=(
  --old "$old"
  --new "$new"
  --out "$new-regressions.md"
  --limit "$limit"
  --min-time-pct 10
  --min-time-ms 0.05
  --min-scratch-kib 100
)

if [[ "$fail_on_regressions" == "1" ]]; then
  compare_args+=(--fail-on-regressions)
fi

python testing/compare_metrics_runs.py "${compare_args[@]}"

echo "Wrote $new-regressions.md"
