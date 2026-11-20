# The landing gate

`scripts/gate.sh` runs the checks a change needs before it lands, and records
what ran. `scripts/gate.py` holds the rules; this page is the short form.

## Lanes

| lane:variant | what runs |
|---|---|
| `host:checks` | formatting, file sizes, names, acceleration inventory (`scripts/ci.sh checks`) |
| `host:main` | all of `scripts/ci.sh`, and `scripts/check-nostd.sh host-scalar host-x86-simd smoke` |
| `bare:thumbv7em`, `bare:aarch64-none`, `bare:riscv32imc` | `scripts/check-nostd.sh` for that target |
| `aarch64:a76` | `scripts/ci-backend-lanes.sh aarch64`, `scripts/op-icount-check.sh` |
| `armv7:neon1`, `armv7:neon0` | `scripts/ci-backend-lanes.sh armv7`, NEON on / off |
| `rvv:v128`, `rvv:v256`, `rvv:v512`, `rvv:voff` | `scripts/ci-backend-lanes.sh rvv`, per VLEN / V off |

A lane name alone means all its variants; `all` means every variant.

## What runs by default

The files changed since `git merge-base origin/dev HEAD` (committed or not,
untracked included) pick the lanes:

- `scripts/gate-lanes.map` first: build files, toolchain, CI scripts and test
  data select every lane; the no_std crates select `bare`.
- A Rust file selects `host:main` and every architecture it names: its own
  cfgs, its path (`neon`, `rvv`, `x86`, ...) and the cfg of the `mod` line
  that includes it. An edit touching no_std code also selects `bare`.
- Generic Rust (no architecture) selects `host:main` only; when its edited
  lines are width-, float- or libm-sensitive (`unsafe`, `as usize`, `f64`
  math, ...) it also selects `armv7`, the 32-bit soft-libm target.
- Documentation no code or script names selects `host:checks`; any other file
  `host:main`.
- A variant more than 10 commits or 3 days behind on `origin/dev`, and a
  blocked variant the change touches, are always included and cannot be
  dropped.

`--lanes LIST` adds lanes; `--drop LANE:REASON` drops a default lane and
records it as not run with the reason; `--dry-run` prints the selection.

## Reuse

Each emulated test run (one crate's tests or doctests on one qemu CPU) has a
content key over everything its result depends on: the built binaries and
libraries, the files it can read, the environment, the CPU and the tools
(`scripts/gate_keys.py`). A run whose key equals a green run's is reported
`REUSED` and not run again. A crate's own runs rerun whenever any file in its
directory changes; other crates reuse when their binaries come out byte-identical
(an rvv-only edit leaves the armv7 binaries of its dependents unchanged). A
failed run records nothing. Keys only match within one worktree path.

## Records

Records live in `EIDOS_GATE_RECORDS` (default `~/.local/state/eidos-gate`). A
green run prints the trailers to commit with (`scripts/gate.sh --trailer`
prints them again):

```
Gate-Lanes: host:checks=passed host:main=passed ... rvv:voff=not-run(behind)
Gate-Tree: <tree id>
```

The push check (`python3 scripts/gate.py verify-push`) refuses a tip without
them, with trailers that differ from the green record of their tree, or with
a tree that differs from the tested one other than by files `origin/dev`
moved and the change did not touch.

## Behind, catch-up, release

`scripts/lanes-behind.sh` prints, per variant, the last commit it passed at.
`scripts/gate.sh --catch-up` (on a clean checkout of `origin/dev`, when no
landing runs) runs the behind variants there; a red one is bisected over its
behind range and blocked until a gate passes it.

`scripts/release-check.sh COMMIT` refuses unless every variant passed at
exactly that commit. It is part of the release tagging step and never runs a
gate itself.
