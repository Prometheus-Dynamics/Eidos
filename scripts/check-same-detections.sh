#!/usr/bin/env bash
# step:same-detections: the default tag detector's output on the digest corpus
# (crates/detectors/examples/detect_digest.rs) is bit-for-bit the same at BASE and
# in this tree, for the host's portable build (default features) and its x86 SIMD
# build (`--features x86,simd`).
#
#   check-same-detections.sh [--report] BASE [REV]
#
# REV (a commit) is measured in place of this tree, from a `git archive` of it like
# BASE's: any pair of commits can be compared (`check-same-detections.sh C^ C`).
#
# One digest tool measures both trees: this tree's (the example and the renderer it
# includes, crates/detectors/tests/support/tag_scene.rs), copied into a `git archive`
# of BASE under the work area and built there against BASE's library crates. Builds
# are release (opt-level 3) without LTO; float results do not depend on either. Each
# side builds with its own toolchain, the channel of its rust-toolchain.toml
# (RUSTUP_TOOLCHAIN): a compiler upgrade alone can move the detector's output, so a
# toolchain change is compared like any other change.
#
# --report: a difference is reported, not failed: every differing frame with its
# detections found on one side only and its largest corner shift, then the totals on
# the last line (`SAME_DETECTIONS_DONE ... differ=N max_shift_px=X`). The gate passes
# it when the change acknowledges an output change (`Output: changed (toolchain)`).
# EIDOS_DETECT_CORPUS, when set, adds recorded frames to the corpus (the example's
# docs).
#
# Exit 0 with `SAME_DETECTIONS_DONE ...` last: every frame's digest is the same.
# Exit 1: a digest differs (the first differing frame and its detections are
# printed), or the tool fails to build or run in this tree.
# Exit 3: the tool does not build against BASE's crates (or BASE's toolchain is not
# installed); exit 4: it fails to run there. Then nothing was compared: the gate
# records `not-run(...)`, never passed.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd -P)
cd "$root"
report=0
if [ "${1:-}" = --report ]; then report=1; shift; fi
base=$(git rev-parse --verify "${1:?usage: check-same-detections.sh [--report] BASE [REV]}^{commit}")
rev=""
[ -n "${2:-}" ] && rev=$(git rev-parse --verify "$2^{commit}")
area=${EIDOS_AREA:-/mnt/nvme-wd/agy/target/eidos}
target=${CARGO_TARGET_DIR:-$root/target}/same-detections
work=${SAME_DETECTIONS_WORK:-$area/wt}
tool=(crates/detectors/examples/detect_digest.rs crates/detectors/tests/support/tag_scene.rs)
for f in "${tool[@]}"; do
    [ -f "$f" ] || { echo "same-detections: $f is missing in this tree"; exit 1; }
done
mkdir -p "$work" "$target"
# One run at a time per work area: the base copy has a fixed path, so its build is
# incremental within a run and its crates never pile up in the target dir.
exec 9>"$work/same-detections.lock"
flock 9
copy=$work/same-detections-base
here=$root
side=tree
[ -n "$rev" ] && here=$work/same-detections-rev && side=rev
out=$(mktemp -d "${TMPDIR:-/tmp}/same-detections.XXXXXX")
cleanup() { rm -rf "$copy" "$out"; if [ "$here" != "$root" ]; then rm -rf "$here"; fi; }
trap cleanup EXIT
# A commit's tree with this tree's digest tool, at DIR.
unpack() { # COMMIT DIR
    rm -rf "$2"
    mkdir -p "$2"
    # --touch: the files get the time of extraction, so cargo never takes an earlier
    # commit's build output for this one's.
    git archive "$1" | tar -x --touch -C "$2"
    for f in "${tool[@]}"; do
        mkdir -p "$2/$(dirname "$f")"
        cp "$f" "$2/$f"
    done
}
unpack "$base" "$copy"
[ -n "$rev" ] && unpack "$rev" "$here"
echo "same-detections: base $(git rev-parse --short=12 "$base") in $copy, measured ${rev:+$(git rev-parse --short=12 "$rev") in }$here"

# The toolchain a tree pins: its rust-toolchain.toml channel (empty: rustup's default).
channel() {
    [ -f "$1/rust-toolchain.toml" ] || return 0
    sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$1/rust-toolchain.toml" | head -1
}
base_tc=$(channel "$copy")
head_tc=$(channel "$here")
installed() { [ -z "$1" ] || rustup toolchain list | grep -q "^$1\(-\| \|$\)"; }
if ! installed "$base_tc"; then
    echo "same-detections: the base's toolchain $base_tc is not installed (rustup toolchain install $base_tc)"
    exit 3
fi
installed "$head_tc" || { echo "FAILED: this tree's toolchain $head_tc is not installed"; exit 1; }
rustc_of() { if [ -n "$1" ]; then RUSTUP_TOOLCHAIN=$1 rustc -V; else rustc -V; fi; }
echo "same-detections: base toolchain ${base_tc:-default} ($(rustc_of "$base_tc")), here ${head_tc:-default} ($(rustc_of "$head_tc"))"

export CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_STRIP=none
# Each side builds in a target dir of its own. Cargo names a workspace crate's build by
# its path inside the workspace, not by the tree it is in, and its dep-info names the
# sources by that relative path: two trees sharing a target dir would take each
# other's (newer) build output as up to date and run one binary on both sides.
build() { # DIR TOOLCHAIN FEATURES BIN SIDE
    local t=$SECONDS
    (cd "$1" && if [ -n "$2" ]; then export RUSTUP_TOOLCHAIN=$2; else unset RUSTUP_TOOLCHAIN; fi &&
        CARGO_TARGET_DIR=$target/$5 cargo build -q --locked --release \
            -p eidos-detectors --example detect_digest ${3:+--features "$3"}) || return 1
    cp "$target/$5/release/examples/detect_digest" "$4"
    echo "    built in $((SECONDS - t)) s: $(sha256sum "$4" | cut -c1-16)"
}
run() { # BIN OUT
    local t=$SECONDS
    "$1" >"$2" || return 1
    echo "    ran in $((SECONDS - t)) s: $(tail -1 "$2")"
}

frames=0
for set in portable x86-simd; do
    features=""
    [ "$set" = x86-simd ] && features=x86,simd
    echo "==> $set${features:+ (--features $features)}: base"
    if ! build "$copy" "$base_tc" "$features" "$out/base-$set" base; then
        echo "same-detections: the digest tool does not build against the base's crates ($set)"
        exit 3
    fi
    if ! run "$out/base-$set" "$out/base-$set.txt"; then
        echo "same-detections: the digest tool fails at the base ($set)"
        exit 4
    fi
    echo "==> $set${features:+ (--features $features)}: this tree"
    build "$here" "$head_tc" "$features" "$out/head-$set" "$side" || { echo "FAILED: the digest tool does not build here ($set)"; exit 1; }
    run "$out/head-$set" "$out/head-$set.txt" || { echo "FAILED: the digest tool fails here ($set)"; exit 1; }
    python3 - "$set" "$out/base-$set.txt" "$out/head-$set.txt" "$report" "$out/summary" <<'EOF' || exit 1
import difflib, math, re, sys

def frames(path):
    """[(frame line, its detail lines)] and the total line."""
    out, total, cur = [], None, None
    for line in open(path):
        line = line.rstrip("\n")
        if line.startswith("frame "):
            cur = (line, [])
            out.append(cur)
        elif line.startswith("total "):
            total = line
        elif line.startswith(" ") and cur:
            cur[1].append(line)
    return out, total

POINT = re.compile(r"(\S+)/(\S+) \(")

def kept(detail):
    """{id: [refined corners of each kept detection with that id, in order]}."""
    out = {}
    for line in detail:
        f = line.split()
        if f[0] != "kept":
            continue
        m = re.search(r" refined(?:\(unrefined\))? \[([^\]]*)\]", line)
        pts = [(float(x), float(y)) for x, y in POINT.findall(m.group(1))] if m else []
        out.setdefault(int(f[3]), []).append(pts)
    return out

def compare(b, h):
    """Detections on one side only, and the largest refined-corner shift of those on both (px).
    Detections of one id pair up nearest first (a frame may hold an id more than once); a pair
    whose corners lie more than a quarter of the tag's side apart is two different detections."""
    kb, kh = kept(b), kept(h)
    only, shift = 0, 0.0
    for i in set(kb) | set(kh):
        a, c = kb.get(i, []), kh.get(i, [])
        pairs = []
        for j, p in enumerate(a):
            for k, q in enumerate(c):
                if len(p) == 4 and len(q) == 4:
                    d = max(math.hypot(x1 - x0, y1 - y0) for (x0, y0), (x1, y1) in zip(p, q))
                    side = sum(math.hypot(p[n][0] - p[n - 1][0], p[n][1] - p[n - 1][1]) for n in range(4)) / 4
                    if d <= 0.25 * side:
                        pairs.append((d, j, k))
        used_a, used_c = set(), set()
        for d, j, k in sorted(pairs):
            if j not in used_a and k not in used_c:
                used_a.add(j)
                used_c.add(k)
                shift = max(shift, d)
        only += len(a) - len(used_a) + len(c) - len(used_c)
    return only, shift

name, base_path, head_path, report, summary = sys.argv[1:]
report = report == "1"
base, base_total = frames(base_path)
head, head_total = frames(head_path)
if not base or base_total is None or head_total is None:
    sys.exit(f"FAILED {name}: a digest is incomplete ({len(base)} base frames, {len(head)} here)")
differ = [i for i in range(max(len(base), len(head)))
          if i >= len(base) or i >= len(head) or base[i][0] != head[i][0]]
if not differ and base_total == head_total:
    print(f"    {name}: {len(base)} frames identical; {head_total}")
    open(summary, "a").write(f"{name} 0 0\n")
    sys.exit(0)
none = ("(none)", [])
if report:
    print(f"REPORT {name}: {len(differ)} of {len(base)} frames differ from the base (acknowledged)")
    most = 0.0
    for i in differ:
        b = base[i] if i < len(base) else none
        h = head[i] if i < len(head) else none
        only, shift = compare(b[1], h[1])
        most = max(most, shift)
        label = (b[0] if b is not none else h[0]).split()[2]
        dets = lambda line: line.split()[3] if line != "(none)" else "-"
        print(f"  {label}: {dets(b[0])} -> {dets(h[0])}, {only} on one side only, max corner shift {shift:.6g} px")
    print(f"REPORT {name}: max corner shift {most:.6g} px\n  base: {base_total}\n  here: {head_total}")
    open(summary, "a").write(f"{name} {len(differ)} {most:.6g}\n")
    sys.exit(0)
print(f"FAILED {name}: {len(differ)} of {len(base)} frames differ from the base")
i = differ[0]
b = base[i] if i < len(base) else ("(no such frame at the base)", [])
h = head[i] if i < len(head) else ("(no such frame here)", [])
only, shift = compare(b[1], h[1])
print(f"  first differing frame:\n    base: {b[0]}\n    here: {h[0]}")
print(f"    {only} detections on one side only, max corner shift {shift:.6g} px")
for line in list(difflib.unified_diff(b[1], h[1], "base", "here", lineterm="", n=0))[:40]:
    print("    " + line)
names = " ".join(base[j][0].split()[2] for j in differ[1:8] if j < len(base))
if names:
    print(f"  also: {names}{' ...' if len(differ) > 8 else ''}")
print(f"  base: {base_total}\n  here: {head_total}")
sys.exit(1)
EOF
    frames=$((frames + $(grep -c '^frame ' "$out/head-$set.txt")))
done
# Totals over both builds: frames that differ (0 unless --report) and the largest corner shift.
read -r differ shift < <(awk '{n += $2; if ($3 + 0 > m) m = $3 + 0} END {printf "%d %.6g\n", n, m + 0}' "$out/summary")
echo "SAME_DETECTIONS_DONE frames=$frames base=$(git rev-parse --short=12 "$base") differ=$differ max_shift_px=$shift"
