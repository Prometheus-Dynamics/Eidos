#!/usr/bin/env bash
# Runs the GPU conformance list (eidos-daedalus `backend_conformance` with the
# `gpu` feature) once per Vulkan driver and prints each adapter's ok, FAIL and
# skipped counts. A local gate for GPU kernel changes: every adapter must end
# with FAIL=0 skipped=0 (see docs/gpu.md, "Conformance").
#
#   scripts/gpu-conformance-adapters.sh [ICD_JSON...]
#
# With no arguments it takes every Vulkan ICD manifest of this machine's
# architecture under /usr/share/vulkan/icd.d and /etc/vulkan/icd.d whose
# driver has a device (by `vulkaninfo --summary`, when installed).
#
# Environment: LOG_DIR (default target/gpu-conformance) holds one log per
# driver; CARGO_TARGET_DIR and the other cargo variables pass through.
# The exit status is non-zero when an adapter has a FAIL or a skipped case,
# or when a run fails or finds no adapter.
set -u
cd "$(dirname "$0")/.."
log_dir=${LOG_DIR:-target/gpu-conformance}
mkdir -p "$log_dir"

icds=("$@")
if [ ${#icds[@]} -eq 0 ]; then
    arch=$(uname -m)
    for icd in /usr/share/vulkan/icd.d/*."$arch".json /etc/vulkan/icd.d/*."$arch".json; do
        [ -e "$icd" ] || continue
        if command -v vulkaninfo > /dev/null &&
            ! VK_DRIVER_FILES=$icd VK_ICD_FILENAMES=$icd timeout 60 vulkaninfo --summary 2> /dev/null |
            grep -q deviceName; then
            continue
        fi
        icds+=("$icd")
    done
fi
if [ ${#icds[@]} -eq 0 ]; then
    echo "no Vulkan driver with a device found" >&2
    exit 1
fi

# Build once; each driver then runs the same test binary.
cargo test -p eidos-daedalus --features gpu --test backend_conformance --no-run || exit 1

status=0
for icd in "${icds[@]}"; do
    name=$(basename "$icd" .json)
    log=$log_dir/$name.log
    VK_DRIVER_FILES=$icd VK_ICD_FILENAMES=$icd \
        cargo test -p eidos-daedalus --features gpu --test backend_conformance -- --nocapture > "$log" 2>&1
    rc=$?
    adapter=$(grep -m1 -E '^conformance gpu (adapter|skipped)' "$log" | sed -E 's/^conformance gpu //')
    ok=$(grep -cE '^conformance [^ ]+ gpu[^ ]* ok' "$log")
    fail=$(grep -cE '^conformance [^ ]+ gpu[^ ]* FAIL' "$log")
    skipped=$(grep -cE '^conformance [^ ]+ gpu[^ ]* skipped' "$log")
    echo "$name: ${adapter:-no adapter line} ok=$ok FAIL=$fail skipped=$skipped rc=$rc ($log)"
    grep -E '^conformance [^ ]+ gpu[^ ]* FAIL' "$log" | cut -c1-200 | sed 's/^/  /'
    case "$adapter" in adapter*) ;; *) status=1 ;; esac
    if [ "$rc" -ne 0 ] || [ "$fail" -ne 0 ] || [ "$skipped" -ne 0 ]; then
        status=1
    fi
done
exit $status
