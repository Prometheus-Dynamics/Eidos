#!/usr/bin/env bash
# aarch64 test runner for CI: cross-builds the test binaries on the host and
# runs them natively on an aarch64 test board over ssh, with qemu-user as the
# fallback. It stands in for `cargo test --target aarch64-unknown-linux-musl`:
#
#   tools/ci/aarch64-native.sh [CARGO TEST ARGS...] [-- HARNESS ARGS...]
#   tools/ci/aarch64-native.sh -q --no-default-features --features neon,simd -p eidos-detectors
#   tools/ci/aarch64-native.sh -p eidos-detectors -- --list
#
# Steps: `cargo test --no-run --message-format=json` (build), one ssh session
# that takes the board lock, unpacks the binaries and their data into a
# staging dir, runs every binary in a chroot there and removes the staging
# dir in a trap (copy, run). Each binary runs from its package dir with the
# same absolute paths as on the host (the chroot mirrors them), so fixtures
# reached through `env!("CARGO_MANIFEST_DIR")` resolve as under qemu. Every
# binary runs even when an earlier one fails (like --no-fail-fast); the exit
# status is 0 only if every binary passed.
#
# Environment:
#   EIDOS_AARCH64_RUNNER   native (default) or qemu: qemu skips the board.
#   EIDOS_NATIVE_CONFIG    board config, a bash file (default
#                          ${XDG_CONFIG_HOME:-~/.config}/eidos/aarch64-native.env).
#                          No config means qemu. It sets:
#     EIDOS_NATIVE_SSH       array: the ssh command and destination
#     EIDOS_NATIVE_STAGE     parent of the staging dir on the board (/data/tmp)
#     EIDOS_NATIVE_CPUS      board CPUs the tests are pinned to (e.g. 0-3)
#     EIDOS_NATIVE_LOCK      board lock file, taken with flock (optional)
#     EIDOS_NATIVE_LOCK_WAIT seconds to wait for it before falling back (600)
#     EIDOS_NATIVE_LOCK_ENV  VAR=value exported while the lock is held (optional)
#     EIDOS_NATIVE_TIMEOUT   seconds per test binary on the board (3600)
#     EIDOS_NATIVE_MIN_FREE_MB  free space to leave on the board (512)
#   EIDOS_NATIVE_EXTRA_DATA  extra host paths to stage (space separated)
#   EIDOS_NATIVE_COLLECT   host dirs the tests write into (space separated,
#                          e.g. "$ACCEL_RESULTS_DIR"): copied back from the
#                          board after the run, merged into the host dirs
#   EIDOS_QEMU_TIMEOUT     seconds per test binary under qemu (0: none)
#   EIDOS_NATIVE_LOG_DIR   where the per-binary outputs go
#                          (default $CARGO_TARGET_DIR/aarch64-native)
#
# Data: the package dirs of the tested binaries, every top-level repo entry a
# binary names as `../../ENTRY` (git-tracked files only), the files named by
# forwarded variables (EIDOS_*, ACCEL_* and RUST_* whose value is an existing
# absolute path) and EIDOS_NATIVE_EXTRA_DATA. The forwarded variables are
# passed to the binaries as qemu would see them, except that ACCEL_RUNNER
# (the conformance evidence's runner label) becomes "board" on the board.
set -uo pipefail

target=aarch64-unknown-linux-musl
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo=$(cd "$here/../.." && pwd)
log() { echo "aarch64-native: $*" >&2; }
now() { date +%s.%N; }
secs() { printf '%.1f' "$(echo "$2 - $1" | bc)"; }

cargo_args=() harness=() quiet=0 seen_dashes=0
for a in "$@"; do
    if ((seen_dashes)); then harness+=("$a"); continue; fi
    case "$a" in
        --) seen_dashes=1 ;;
        -q | --quiet) quiet=1; cargo_args+=("$a") ;;
        *) cargo_args+=("$a") ;;
    esac
done
# cargo passes --quiet to the harness under `cargo test -q`.
((quiet)) && harness=(--quiet "${harness[@]}")

export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER:-rust-lld}"
target_dir=$(cd "$repo" && cargo metadata --format-version 1 --no-deps 2>/dev/null |
    python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
[ -n "$target_dir" ] || { log "cargo metadata failed"; exit 2; }
out_dir="${EIDOS_NATIVE_LOG_DIR:-$target_dir/aarch64-native}/run-$$"
mkdir -p "$out_dir"

# --- build -----------------------------------------------------------------
t_build=$(now)
(cd "$repo" && cargo test --target "$target" --no-run --message-format=json-render-diagnostics \
    "${cargo_args[@]}") >"$out_dir/build.json"
rc=$?
t_built=$(now)
if ((rc != 0)); then
    log "build failed (exit $rc)"
    exit "$rc"
fi
# One line per test binary, in cargo's order: executable, package dir, package name.
python3 -I - "$out_dir/build.json" >"$out_dir/binaries.tsv" <<'PY'
import json, sys, tomllib, os
for line in open(sys.argv[1]):
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get("reason") != "compiler-artifact" or not m.get("executable"):
        continue
    if not m.get("profile", {}).get("test"):
        continue
    manifest = m["manifest_path"]
    with open(manifest, "rb") as f:
        name = tomllib.load(f)["package"]["name"]
    print(m["executable"], os.path.dirname(manifest), name, sep="\t")
PY
mapfile -t rows <"$out_dir/binaries.tsv"
log "built ${#rows[@]} test binaries in $(secs "$t_build" "$t_built") s"

# Variables the binaries see, as under qemu.
forward=()
while IFS= read -r v; do forward+=("$v"); done < <(env | grep -E '^(EIDOS_|ACCEL_|RUST_)' |
    grep -vE '^(EIDOS_NATIVE_|EIDOS_AARCH64_RUNNER|EIDOS_QEMU_TIMEOUT|RUSTFLAGS|RUSTDOCFLAGS|RUSTC|RUSTUP_)')

# --- summary of one run's output ---------------------------------------------
summarize() { # MODE: reads $out_dir/*.out, prints totals, returns failure count
    local mode=$1 failed=0 p=0 f=0 i=0 n=0
    for row in "${rows[@]}"; do
        local bin name rcf
        bin=${row%%$'\t'*}; name=$(basename "$bin")
        rcf="$out_dir/$name.rc"
        n=$((n + 1))
        local rc; rc=$(cat "$rcf" 2>/dev/null || echo missing)
        [ "$rc" = 0 ] || { failed=$((failed + 1)); log "FAILED: $name (exit $rc), output in $out_dir/$name.out"; }
        read -r a b c < <(grep -hoE 'test result: [A-Za-z]+\. [0-9]+ passed; [0-9]+ failed; [0-9]+ ignored' \
            "$out_dir/$name.out" 2>/dev/null | awk '{p+=$4; f+=$6; i+=$8} END {print p+0, f+0, i+0}')
        p=$((p + a)); f=$((f + b)); i=$((i + c))
    done
    log "$mode: $n binaries, $p passed, $f failed, $i ignored, $failed binaries failed"
    return "$failed"
}

# --- qemu --------------------------------------------------------------------
run_qemu() {
    local t0 t1 qt=${EIDOS_QEMU_TIMEOUT:-0}
    command -v qemu-aarch64-static >/dev/null || { log "qemu-aarch64-static missing"; exit 2; }
    t0=$(now)
    for row in "${rows[@]}"; do
        IFS=$'\t' read -r bin dir pkg <<<"$row"
        local name; name=$(basename "$bin")
        echo "     Running $name (qemu)" >&2
        (cd "$dir" && CARGO_MANIFEST_DIR="$dir" CARGO_PKG_NAME="$pkg" \
            timeout "$qt" qemu-aarch64-static "$bin" "${harness[@]}") >"$out_dir/$name.out" 2>&1 </dev/null
        echo $? >"$out_dir/$name.rc"
        cat "$out_dir/$name.out"
    done
    t1=$(now)
    log "qemu: run $(secs "$t0" "$t1") s"
    log "times: build $(secs "$t_build" "$t_built") s, copy 0 s, run $(secs "$t0" "$t1") s (qemu)"
    summarize qemu
    exit $(($? ? 1 : 0))
}

fallback() { log "$1; falling back to qemu"; run_qemu; }

[ "${EIDOS_AARCH64_RUNNER:-native}" = qemu ] && { log "EIDOS_AARCH64_RUNNER=qemu"; run_qemu; }
config="${EIDOS_NATIVE_CONFIG:-${XDG_CONFIG_HOME:-$HOME/.config}/eidos/aarch64-native.env}"
[ -f "$config" ] || fallback "no board config ($config)"
# shellcheck source=/dev/null
. "$config"
declare -p EIDOS_NATIVE_SSH >/dev/null 2>&1 || fallback "EIDOS_NATIVE_SSH unset in $config"
ssh_cmd=("${EIDOS_NATIVE_SSH[@]}")
stage_parent=${EIDOS_NATIVE_STAGE:-/data/tmp}
cpus=${EIDOS_NATIVE_CPUS:-0}
lock=${EIDOS_NATIVE_LOCK:-}
lock_wait=${EIDOS_NATIVE_LOCK_WAIT:-600}
lock_env=${EIDOS_NATIVE_LOCK_ENV:-}
per_bin=${EIDOS_NATIVE_TIMEOUT:-3600}
min_free=${EIDOS_NATIVE_MIN_FREE_MB:-512}

timeout 60 "${ssh_cmd[@]}" -o ConnectTimeout=15 true </dev/null 2>"$out_dir/ssh-probe.err" ||
    fallback "board unreachable ($(tail -1 "$out_dir/ssh-probe.err"))"

# --- stage -------------------------------------------------------------------
# The launcher (tools/ci/runpin.rs), cached per source hash.
runpin="$target_dir/aarch64-native/runpin-$(sha256sum "$here/runpin.rs" | cut -c1-12)"
if [ ! -x "$runpin" ]; then
    (cd "$repo" && rustc -O --edition 2024 --target "$target" -C linker=rust-lld -C strip=symbols \
        -o "$runpin" "$here/runpin.rs") || fallback "cannot build runpin"
fi

t_copy=$(now)
list="$out_dir/stage.list"
: >"$list"
add_tracked() { # PATH: its git-tracked files, or the path itself outside the repo
    case "$1" in
        "$repo"/* | "$repo") (cd "$repo" && git ls-files -z -- "${1#"$repo"/}" | tr '\0' '\n' | sed "s|^|$repo/|") >>"$list" ;;
        *) [ -e "$1" ] && echo "$1" >>"$list" ;;
    esac
}
bins=()
for row in "${rows[@]}"; do
    IFS=$'\t' read -r bin dir _ <<<"$row"
    bins+=("$bin")
    add_tracked "$dir"
done
# The board gets copies without debug info (about a fifth of the size; the
# symbols stay, so backtraces still name functions).
ship="$out_dir/bin"
mkdir -p "$ship"
strip_tool=$(command -v llvm-strip || command -v aarch64-linux-gnu-strip || true)
printf '%s\0' "${bins[@]}" | xargs -0 -n 1 -P "${CARGO_BUILD_JOBS:-4}" sh -c \
    'if [ -z "$1" ] || ! "$1" --strip-debug -o "$2/${3##*/}" "$3" 2>/dev/null; then cp "$3" "$2/"; fi' \
    strip "$strip_tool" "$ship"
# One pass over the binaries for the `../../ENTRY` names they hold.
named=$(LC_ALL=C grep -aohE '\.\./\.\./[A-Za-z0-9_.-]+' "$ship"/* | cut -d/ -f3 | sort -u)
while IFS= read -r entry; do
    grep -qxF -- "$entry" <<<"$named" && add_tracked "$repo/$entry"
done < <(cd "$repo" && git ls-files | cut -d/ -f1 | sort -u)
for v in "${forward[@]}"; do
    val=${v#*=}
    case "$val" in /*) [ -e "$val" ] && add_tracked "$val" ;; esac
done
for p in ${EIDOS_NATIVE_EXTRA_DATA:-}; do add_tracked "$(realpath "$p")"; done
sort -u -o "$list" "$list"
data_kb=$(tr '\n' '\0' <"$list" | du -cks --files0-from=- 2>/dev/null | tail -1 | cut -f1)
bin_kb=$(du -cks "$ship" "$runpin" | tail -1 | cut -f1)
need_mb=$(((data_kb + bin_kb) / 1024 + min_free))
log "staging $(wc -l <"$list") data files (${data_kb} KiB) and ${#bins[@]} binaries (${bin_kb} KiB)"

board_env=()
for v in "${forward[@]}"; do
    case "$v" in ACCEL_RUNNER=*) board_env+=(ACCEL_RUNNER=board) ;; *) board_env+=("$v") ;; esac
done
collect=()
for d in ${EIDOS_NATIVE_COLLECT:-}; do collect+=("$(realpath -m "$d")"); done

id="$(hostname -s)-$$-$(date +%s)"
stage="$stage_parent/eidos-ci-$id"
root="$stage/root"

# The board side: lock, space check, unpack, run, clean up in a trap.
# Exit 75: lock not had in time; 76: not enough space; 77: unpack failed.
q() { printf '%q' "$1"; }
{
    echo "set -u"
    echo "stage=$(q "$stage") root=$(q "$root")"
    echo 'cleanup() { umount "$root/proc" 2>/dev/null; if mountpoint -q "$root/proc" 2>/dev/null; then echo "@@NATIVE-WARN proc still mounted, staging kept: $stage"; else rm -rf "$stage"; fi; }'
    if [ -n "$lock" ]; then
        echo "exec 9>$(q "$lock")"
        echo "flock -w $lock_wait 9 || { echo @@NATIVE-NOLOCK; exit 75; }"
    fi
    echo "echo @@NATIVE-LOCKED"
    [ -n "$lock_env" ] && echo "export $(q "$lock_env")"
    echo "trap cleanup EXIT; trap 'exit 129' HUP; trap 'exit 130' INT; trap 'exit 141' PIPE; trap 'exit 143' TERM"
    echo "mkdir -p $(q "$stage_parent")"
    echo "free=\$(df -m $(q "$stage_parent") | awk 'NR==2 {print \$4}')"
    echo "[ \"\$free\" -ge $need_mb ] || { echo \"@@NATIVE-NOSPACE \$free MB free, need $need_mb\"; exit 76; }"
    echo 'mkdir -p "$root" && cd "$root" && gunzip -c | tar -xf - || { echo @@NATIVE-UNPACK-FAILED; exit 77; }'
    echo 'mkdir -p "$root/tmp" "$root/proc" "$root/dev" && chmod 1777 "$root/tmp"'
    for n in "null 1 3" "zero 1 5" "random 1 8" "urandom 1 9"; do
        set -- $n
        echo "mknod -m 666 \"\$root/dev/$1\" c $2 $3 2>/dev/null"
    done
    echo "mkdir -p $(q "$root$target_dir/tmp")"
    for d in "${collect[@]}"; do echo "mkdir -p $(q "$root$d")"; done
    echo 'mount -t proc proc "$root/proc" || echo "@@NATIVE-WARN no /proc in the chroot"'
    echo "echo @@NATIVE-STAGED"
    for row in "${rows[@]}"; do
        IFS=$'\t' read -r bin dir pkg <<<"$row"
        name=$(basename "$bin")
        envs=(env "CARGO_MANIFEST_DIR=$dir" "CARGO_PKG_NAME=$pkg" "TMPDIR=/tmp" "${board_env[@]}")
        cmd=("${envs[@]}" chroot "$root" /.ci/runpin "$dir" "$cpus" "$per_bin" "/.ci/bin/$name" "${harness[@]}")
        echo "echo @@NATIVE-BEGIN $name"
        printf '%q ' "${cmd[@]}"
        echo '</dev/null 2>&1; rc=$?'
        echo "echo @@NATIVE-END $name \$rc"
    done
    if ((${#collect[@]})); then
        echo "echo @@NATIVE-COLLECT-BEGIN"
        printf 'tar -C "$root" -cf - %s | gzip -c | base64\n' "$(for d in "${collect[@]}"; do printf '%q ' "${d#/}"; done)"
        echo "echo @@NATIVE-COLLECT-END"
    fi
    echo "echo @@NATIVE-DONE"
} >"$out_dir/board.sh"

# One stream: the stripped binaries under .ci/bin, the launcher, the data at its
# absolute path (relative to the chroot).
gz=gzip; command -v pigz >/dev/null && gz=pigz
stream() {
    tar -C / -cf - \
        --transform "s|^${runpin#/}\$|.ci/runpin|" \
        --transform "s|^${ship#/}/|.ci/bin/|" \
        "${runpin#/}" "${ship#/}" -T <(sed 's|^/||' "$list") | "$gz" -1 -c
}

t_ssh=$(now) t_locked=""
t_staged="" t_end="" status=0 cur="" collecting=0
: >"$out_dir/collect.b64"
# The board script goes in as the ssh command; stdin carries the tar stream.
while IFS= read -r line; do
    case "$line" in
        @@NATIVE-LOCKED) t_locked=$(now); log "board lock had after $(secs "$t_ssh" "$t_locked") s" ;;
        @@NATIVE-STAGED) t_staged=$(now); log "staged (pack, copy, unpack) in $(secs "$t_locked" "$t_staged") s on $(q "$stage")" ;;
        @@NATIVE-BEGIN\ *) cur=${line#@@NATIVE-BEGIN }; : >"$out_dir/$cur.out"; echo "     Running $cur (board)" >&2 ;;
        @@NATIVE-END\ *) set -- ${line#@@NATIVE-END }; echo "$2" >"$out_dir/$1.rc"; cur="" ;;
        @@NATIVE-COLLECT-BEGIN) t_end=$(now); collecting=1 ;;
        @@NATIVE-COLLECT-END) collecting=0 ;;
        @@NATIVE-DONE) [ -n "$t_end" ] || t_end=$(now); done_seen=1 ;;
        @@NATIVE-NOLOCK) status=75 ;;
        @@NATIVE-NOSPACE*) status=76; log "${line#@@NATIVE-}" ;;
        @@NATIVE-UNPACK-FAILED) status=77 ;;
        @@NATIVE-WARN*) log "${line#@@NATIVE-}" ;;
        *) if ((collecting)); then echo "$line" >>"$out_dir/collect.b64"; continue; fi
           if [ -n "$cur" ]; then echo "$line" >>"$out_dir/$cur.out"; fi; echo "$line" ;;
    esac
done < <(stream | "${ssh_cmd[@]}" -o ServerAliveInterval=15 -o ServerAliveCountMax=4 "sh -c $(q "$(cat "$out_dir/board.sh")")"; echo "@@SSH-EXIT $?" >"$out_dir/ssh.rc")
ssh_rc=$(sed -n 's/^@@SSH-EXIT //p' "$out_dir/ssh.rc")

case "$status" in
    75) fallback "board lock $lock not had within $lock_wait s" ;;
    76) fallback "not enough space on the board" ;;
    77) fallback "unpacking on the board failed" ;;
esac
if [ -z "${done_seen:-}" ]; then
    # The session broke off (ssh exit $ssh_rc): rerun everything under qemu.
    fallback "board session ended early (ssh exit $ssh_rc)"
fi
if ((${#collect[@]})); then
    # Paths relative to / , only under the requested dirs.
    base64 -d "$out_dir/collect.b64" | tar -C / -xzf - "${collect[@]#/}" ||
        { log "collecting ${collect[*]} from the board failed"; exit 1; }
    log "collected ${collect[*]}"
fi
log "times: build $(secs "$t_build" "$t_built") s, prep $(secs "$t_copy" "$t_ssh") s, lock wait $(secs "$t_ssh" "$t_locked") s, copy $(secs "$t_locked" "$t_staged") s, run $(secs "$t_staged" "$t_end") s (board, CPUs $cpus)"
summarize board
exit $(($? ? 1 : 0))
