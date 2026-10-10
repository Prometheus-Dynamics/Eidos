#!/usr/bin/env bash
# Quick backend coverage check for the Daedalus nodes: runs
# `crates/daedalus/tests/backend_coverage.rs` once per vector build and prints
# one table of every catalog node and the backend it ran in each build, with
# the holes (scalar or unreported in a vector build) marked and listed.
#
#   scripts/simd-coverage.sh            # simd, x86, and neon under qemu if available
#   scripts/simd-coverage.sh simd x86   # only these builds
#   STRICT=1 scripts/simd-coverage.sh   # exit non-zero on any hole
#
# Builds: simd (portable), x86 (host intrinsics), neon (aarch64-unknown-linux-musl
# under qemu-aarch64-static, skipped when the target or qemu is missing).
# A scalar cell is `by-design` when the node is listed in the test's
# SCALAR_BY_DESIGN, and `by-policy` when docs/backend-coverage-policy.csv marks
# the node's operation inapplicable on that axis for that input; the policy
# reason for each by-policy node is printed after the table.
# For the op-level ledger across every format and path, see
# scripts/backend-coverage.py.
set -uo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

builds=("$@")
if [[ ${#builds[@]} -eq 0 ]]; then
    builds=(simd x86 neon)
fi

aarch64_target=aarch64-unknown-linux-musl
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

run_build() {
    local build="$1"
    local -a cargo_args=(test -q -p eidos-daedalus --test backend_coverage --features "$build")
    case "$build" in
        neon)
            if ! rustup target list --installed 2>/dev/null | grep -qx "$aarch64_target" \
                || ! command -v qemu-aarch64-static >/dev/null; then
                echo "==> skipping neon ($aarch64_target or qemu-aarch64-static missing)" >&2
                return 0
            fi
            cargo_args+=(--target "$aarch64_target")
            export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
            export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER=qemu-aarch64-static
            ;;
    esac
    echo "==> $build" >&2
    EIDOS_BACKEND_COVERAGE_STRICT=0 cargo "${cargo_args[@]}" -- --nocapture --test-threads=1 \
        >"$out/$build.log" 2>&1
    local status=$?
    grep '^backend-coverage ' "$out/$build.log" >"$out/$build.rows" || true
    grep '^backend-policy ' "$out/$build.log" >"$out/$build.policy" || true
    if [[ $status -ne 0 ]]; then
        echo "==> $build: the check itself failed (exit $status); log follows" >&2
        tail -40 "$out/$build.log" >&2
        return 1
    fi
}

failed=0
for build in "${builds[@]}"; do
    run_build "$build" || failed=1
done

python3 - "$out" "${builds[@]}" <<'EOF'
import pathlib
import sys

out = pathlib.Path(sys.argv[1])
builds = sys.argv[2:]
# (node, input) -> {axis: (status, backend)}
cells = {}
axes = []
# (axis, node) -> policy reason, and the inputs it covers
policy = {}
for build in builds:
    rows = out / f"{build}.rows"
    if not rows.exists():
        continue
    for line in rows.read_text().splitlines():
        _, axis, node, inp, status, backend, _pixels = line.split(" ", 6)
        if axis not in axes:
            axes.append(axis)
        cells.setdefault((node, inp), {})[axis] = (status, backend)
    reasons = out / f"{build}.policy"
    if reasons.exists():
        for line in reasons.read_text().splitlines():
            _, axis, node, inp, reason = line.split(" ", 4)
            policy.setdefault((axis, node), (reason, []))[1].append(inp)

if not cells:
    print("no coverage rows collected")
    sys.exit(0)

mark = {
    "vector": "ok",
    "by-design": "by-design",
    "by-policy": "by-policy",
    "scalar": "SCALAR",
    "unreported": "UNREPORTED",
}
node_w = max(len(f"{n} [{i}]") for n, i in cells)
col_w = max([12] + [len(a) for a in axes])
print(f"{'node [input]':<{node_w}}  " + "  ".join(f"{a:<{col_w}}" for a in axes))
holes = {a: [] for a in axes}
for (node, inp), by_axis in sorted(cells.items()):
    row = []
    for axis in axes:
        status, backend = by_axis.get(axis, ("-", ""))
        label = mark.get(status, status)
        if status in ("scalar", "unreported"):
            holes[axis].append(f"{node} [{inp}]")
        row.append(f"{label:<{col_w}}")
    print(f"{node + ' [' + inp + ']':<{node_w}}  " + "  ".join(row))

print()
total = len(cells)
for axis in axes:
    covered = sum(
        1 for c in cells.values() if c.get(axis, ("",))[0] in ("vector", "by-design", "by-policy")
    )
    by_policy = sum(1 for c in cells.values() if c.get(axis, ("",))[0] == "by-policy")
    print(
        f"{axis}: {covered}/{total} node inputs vector, by design or by policy "
        f"({by_policy} by policy), {len(holes[axis])} holes"
    )
any_holes = any(holes.values())
if policy:
    print("\nby-policy cells (the op-level policy marks the node's operation inapplicable):")
    for (axis, node), (reason, inputs) in sorted(policy.items()):
        print(f"  {axis} {node} [{', '.join(inputs)}]: {reason}")
for axis in axes:
    if holes[axis]:
        print(f"\nwarning: {axis} holes:")
        for hole in holes[axis]:
            print(f"  {hole}")
(out / "holes").write_text("1" if any_holes else "0")
EOF

if [[ "${STRICT:-0}" == "1" && -f "$out/holes" && "$(cat "$out/holes")" == "1" ]]; then
    exit 1
fi
exit $failed
