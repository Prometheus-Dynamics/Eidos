#!/bin/sh
# Timed runs on the CM5 (busybox ash), one input group per call.
#
#   board.sh GROUP RAW W H "DETECTORS" ROUNDS
#
# Layout under K=/data/tmp/eidos-napa (KIT= to change): bin/ (the aarch64 runners,
# pincpu), run_group.sh, results/GROUP/. Every detector runs pinned to CPU 3 (CPU=),
# one thread, while holding /run/lock/raze-gpu.lock (the board's shared timing lock).
# Round r1 runs the detectors in the given order, r2 in reverse, and so on.
# DETECTORS is run_group.sh's list; AprilTag and OpenCV need NAPA_COMPARE_REFS=1 (passed
# through to run_group.sh). Services named in STOP (required, may be empty: the board's vision service) are stopped for the run and
# started again on exit, also on error or interrupt; the governor and clock are left
# as they are and logged. The whole call holds $K/run.lock, so a waiter can block on
# it (`flock $K/run.lock true`) instead of polling. Each call's environment and `top` go to
# env_STAMP.txt and top_*_STAMP.txt, so a later call on the same group adds to it.
# RAZE_LOCK_HELD=1: an outer session driver already holds raze-gpu.lock (and has stopped
# the services) for the whole session, so the per-detector flock is skipped; taking it again
# from here would wait on that driver forever.
set -u
K=${KIT:-/data/tmp/eidos-napa}
GROUP=$1; RAW=$2; W=$3; H=$4; DETS=$5; ROUNDS=${6:-1}
CPU=${CPU:-3}
STOP=${STOP?set STOP to the services to stop during the run}
OUT=$K/results/$GROUP
mkdir -p "$OUT"
STAMP=$(date +%s)
# LOCKED=1: the caller already holds $K/run.lock on fd 9 (inherited), so a waiter that
# starts right after the launch cannot slip in before this call takes it.
if [ "${LOCKED:-0}" != 1 ]; then
    exec 9> "$K/run.lock"
    flock 9
fi
stopped=""
restore() {
    for s in $stopped; do
        systemctl start "$s" && echo "restarted $s: $(systemctl is-active "$s")"
    done
    stopped=""
}
trap restore EXIT
trap 'exit 130' INT TERM HUP
{
    echo "date $(date -u +%Y-%m-%dT%H:%M:%SZ) group $GROUP raw $RAW ${W}x$H rounds $ROUNDS cpu $CPU"
    uname -a
    grep -E '^(PRETTY_NAME|BUILD_ID)=' /etc/os-release
    grep -m1 -i 'CPU part' /proc/cpuinfo
    echo "governor $(cat /sys/devices/system/cpu/cpufreq/policy0/scaling_governor) cur $(cat /sys/devices/system/cpu/cpufreq/policy0/scaling_cur_freq)"
    command -v vcgencmd > /dev/null 2>&1 && echo "$(vcgencmd get_throttled) $(vcgencmd measure_temp)"
    grep -E 'MemTotal|MemAvailable' /proc/meminfo
    echo "loadavg $(cat /proc/loadavg)"
    sha256sum "$K"/bin/* "$RAW"
} > "$OUT/env_$STAMP.txt" 2>&1
for s in $STOP; do
    if [ "$(systemctl is-active "$s")" = active ]; then
        systemctl stop "$s" && stopped="$stopped $s" && echo "stopped $s"
    fi
done
top -bn1 2> /dev/null | head -12 > "$OUT/top_start_$STAMP.txt"
r=1
while [ $r -le "$ROUNDS" ]; do
    order=$DETS
    if [ $((r % 2)) = 0 ]; then
        order=""; for d in $DETS; do order="$d $order"; done
    fi
    for d in $order; do
        lock="flock /run/lock/raze-gpu.lock"
        [ "${RAZE_LOCK_HELD:-0}" = 1 ] && lock=""
        $lock env CPU=$CPU PIN="$K/bin/pincpu $CPU" \
            sh "$K/run_group.sh" "$K/bin" "$RAW" "$W" "$H" "$OUT" "$d" 0 "r$r" || exit 1
    done
    r=$((r + 1))
done
{
    echo "end $(date -u +%Y-%m-%dT%H:%M:%SZ) loadavg $(cat /proc/loadavg)"
    command -v vcgencmd > /dev/null 2>&1 && echo "$(vcgencmd get_throttled) $(vcgencmd measure_temp)"
} >> "$OUT/env_$STAMP.txt"
top -bn1 2> /dev/null | head -12 > "$OUT/top_end_$STAMP.txt"
(cd "$OUT" && sha256sum *.jsonl *.csv > SHA256SUMS.out)
echo "BOARD_GROUP_DONE $GROUP"
