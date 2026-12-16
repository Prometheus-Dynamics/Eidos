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

The files changed since `git merge-base origin/next HEAD` (committed or not,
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
- A variant more than 10 commits or 3 days behind on `origin/next`, and a
  blocked variant the change touches, are always included and cannot be
  dropped.

Every variant the change does not select, when crate code changed, gets a
compile-only cross check: `cargo check --tests` with that lane's target,
features and flags on the touched crates and every crate that depends on
them (bare targets: `scripts/check-nostd.sh` with `NOSTD_CHECK_ONLY=1`, no
lints, no firmware link). It catches a lane broken through a caller or a
dependent crate, which the files' own cfgs do not show (a generic helper's
signature changed under a NEON kernel; a 64-bit atomic in a crate the
32-bit bare targets build). It is recorded as `not-run(compiled-only)`: never `passed`,
the lane stays behind for tests, and release-check does not accept it.

Its limit: it does not run anything. A change that compiles everywhere but
changes what a lane's code computes (a generic helper's result that only a
NEON kernel uses, say) passes the check; only that lane's tests catch it,
at its catch-up run (the variant is behind, so the catch-up rule runs it
within 10 commits or 3 days, and bisects and blocks it when red). Add the
lane with `--lanes` when you know a generic change reaches it.

`step:shipped-paths` (`scripts/check-shipped-paths.sh`) builds every
cdylib and staticlib of the workspace in release, what ships, and fails when
one holds a path of the build machine: the repository root, `HOME`,
`EIDOS_AREA`, the cargo home, `TMPDIR` or `/tmp`. It is a release build, so
it is not in every gate: it runs on a full run (which every change to the
manifests, the lock file, `.cargo`, the toolchain or a `build.rs` makes, by
`gate-lanes.map`) and when the check itself or `scripts/cargo-home.sh`
changes, and it adds `host:main`. A red step turns the gate red. Its limit:
crate code that starts embedding an absolute path (`env!("CARGO_MANIFEST_DIR")`
in shipped code, say) is caught at the next full run, not at its own gate.
Test and dev binaries are not shipped and keep their paths (the dependency
sources' line tables).

`step:dylib-load` (`scripts/check-dylib-load.sh`) runs
`crates/daedalus/tests/dylib_load.rs`, which plain test runs skip
(`#[ignore]`: it starts its own cargo build of `eidos-daedalus-plugin`): the
loader plugin builds as a cdylib, opens with `daedalus_loader::Loader`, and
joins a registry, and the in-process detector template runs. It runs on a
full run, when the script changes, and when the change touches
`eidos-daedalus-plugin` or a workspace crate it builds from (its dependents,
by `cargo metadata`, include the plugin), so not in every gate. A red step
turns the gate red; only `DYLIB_LOAD_DONE` as the last line counts as passed.

`--lanes LIST` adds lanes; `--drop LANE:REASON` drops a default lane and
records it as not run with the reason; `--dry-run` prints the selection.
`--only LANES` runs exactly those lanes and nothing else (no drift catch-up,
no compile-only cross check): every other variant is recorded
`not-run(behind)` and stays behind for its catch-up. Use it when the change
touches one architecture only, e.g. `scripts/gate.sh --only host`.

A manifest change that edits only `license` lines selects `host:checks`, as
the licence texts do: no build or test reads them.

## Speed changes: same output, and corners against truth

A speed change to the tag detector must keep what it outputs. Two checks
hold it to that:

**`Output: unchanged`.** A commit that claims to move no output carries the
trailer

```
Output: unchanged
```

(in the trailer block, beside `Co-Authored-By:`). It means: every detection
the default tag detector reports, on every input, is bit-for-bit what it was
before the commit: the same ids, rotations and Hamming distances, the same
integer quads, the same sub-pixel and refined corners to the last `f32` bit
with the same `refined` flags, and the same rejected candidates with their
reasons. A change that moves one corner by one ULP does not carry it; it says
what moved and by how much instead, and `corner_truth` (below) judges it.

When any commit since the merge-base carries the trailer (or with
`scripts/gate.sh --same-output`), the gate runs `step:same-detections`
(`scripts/check-same-detections.sh BASE`, BASE the merge-base): it builds the
digest tool, `crates/detectors/examples/detect_digest.rs`, against the
merge-base's crates (a `git archive` of it under the work area, removed
afterwards) and against the gated tree, each in the host's portable build and
its x86 SIMD build (`--features x86,simd`), runs both, and compares them frame
by frame. Each side builds with its own toolchain: the channel of its
`rust-toolchain.toml`, through `RUSTUP_TOOLCHAIN`. A base whose toolchain is
not installed is not compared (`not-run`, below).

**A toolchain change is an output change until shown otherwise.** A compiler
upgrade alone moves the detector's output (one source built with Rust 1.99.0
and 1.100.1 gave different corners on 165 of 200 frames), so a change to
`rust-toolchain.toml` or to a manifest's `rust-version` line runs the step
too, with no trailer needed. It must pass, or a commit of the change must
acknowledge the output change with the trailer

```
Output: changed (toolchain)
```

(any value starting with `changed`). Then the step is a report: it lists
every differing frame, with its detection counts on both sides, the
detections found on one side only and the largest refined-corner shift, ends
with the totals (`SAME_DETECTIONS_DONE ... differ=N max_shift_px=X`), and is
recorded `step:same-detections=reported(N-frames-differ,max-shift-Xpx)`, which
leaves the gate green: the shift is on the record, and `corner_truth` judges
the corners against truth. A report only acknowledges the toolchain: when a
commit of the range also says `Output: unchanged`, or with `--same-output`,
any difference fails. Land a toolchain upgrade on its own, so the report
measures the compiler alone. The tool renders a fixed, seeded corpus in-process with
`corner_truth`'s renderer (`crates/detectors/tests/support/tag_scene.rs`):
320x240, 640x480 and 1280x800 frames, each a grid of tags of one of six
dictionaries (ArUco 4x4, 5x5, 6x6; AprilTag 16h5, 25h9, 36h11) in one style
(mixed, motion-blurred, low-contrast, steeply tilted, small, noisy) through
the still search (`apply_still_frame_into`), and per size two ten-frame
sequences of drifting tags through the tracked path (`apply_frame_into`).
It prints one line per frame, a hash of that frame's detections (the fields
above), and a total. `EIDOS_DETECT_CORPUS=DIR` adds recorded frames:
`DIR/corpus-WxH/frames.raw`, 8-bit grey, `W * H` bytes a frame.

The tree's tool measures both sides, so a change to the corpus or the hash is
never read as a change of output. A differing digest fails the step and turns
the gate red; the log names the first differing frame and the detections
that differ in it. A base the tool cannot build against (an API the tool uses
is newer than the base) or run at is recorded
`step:same-detections=not-run(tool-does-not-build-at-base)` or
`not-run(tool-fails-at-base)`: nothing was compared, so it is never passed. By hand,
`scripts/check-same-detections.sh A B` compares any two commits the same
way (`C^ C`: what commit C did to the output), and `--report` lists every
differing frame instead of failing.
Its limit: it compares the host's builds only. The NEON and RVV kernels are
held to the portable path's output by their own lanes' tests, and to the
truth by `corner_truth`; a compiler change that moves only their output is
not seen here.

**`corner_truth`.** `crates/detectors/tests/corner_truth.rs` is the corner
error gate beside the detection tests' recall: motion-blurred, low-contrast
and steeply tilted tags rendered through a pinhole at known poses, every tag
found (but a listed known miss), and per kind the median, 95th percentile and
worst corner error and the tags over 1 px within fixed limits. It runs in
every lane that can change detector output: `host:main` with the portable
kernels (`cargo test --workspace`) and with the x86 SIMD kernels
(`cargo test -p eidos-detectors --features x86,simd`), and every
`aarch64`, `armv7` and `rvv` variant (the lanes run all of
`eidos-detectors`' tests). A change that keeps the same output passes it by
construction; one that does not must pass it.

## Two rules

**Changing the measurer selects everything it measures.** A change to a
check's own tool, case list, script or baseline selects every lane and every
case it checks: the lane scripts, qemu wrappers, the no_std script, the gate
scripts, `tools/ci/*` and a nextest config (`.config/*`) select every lane.
`scripts/op-icount-check.sh` counts every op (`eidos-core` and its
dependents) whenever its counting tool, case list or the code they share
change: anything in `crates/benches` (`op_metrics`, `qemu_icount`, the
cases), `scripts/op-metrics.py`, `scripts/op-icount-check.sh`,
`docs/op-icount-baseline.csv`; also when `aarch64:a76` runs for a change
that touches no crate. Otherwise it counts the ops of the touched crates and
their dependents. `--dry-run` prints
which crates it counts.

**Zero items is a failure.** Every step that runs a filtered set says how many
items it ran and fails on zero: `scripts/op-icount-check.sh` when its
selection matches no case, a lane whose crate list is empty or whose selected
variant ran no crate, a nextest run of zero tests (`--no-tests fail`), a
no_std section whose target is not installed. The one exception is a
selection that itself says there is nothing to run here: op-icount on crates
with no op in the baseline (exit 3), a compile-only check on crates none of
which build for that lane (exit 3), a crate with no tests of its own
(`eidos-accel-conform`, built and not run). Those are recorded as not run with
the reason, never as passed: `step:op-icount=not-run(...)` in `Gate-Lanes`,
`not-run(nothing-to-check)` for the variant.

## Bounds

Every gate step, every emulated test run (one crate's tests or doctests on
one qemu CPU) and every counted op-icount case runs under
`scripts/gate_case.py`, which bounds CPU time and progress, never wall time
alone:

- **CPU bound**: the user+sys CPU of the case's whole process tree (the
  supervisor is a child subreaper, so a child that starts its own session or
  loses its parent still counts) may not pass 3x the most a green run of the
  same key used on this machine (`cases.tsv` in the gate records, appended
  after every green run), with a floor per kind (step 3000 s, which covers a
  cold build; run 120 s; case 60 s); a key with no green run yet gets its
  kind's default. Over it: `slow`, the tree is killed, the gate goes red and
  names the case.
- **Stall**: no CPU gained for a while (step 600 s, run 300 s, case 120 s)
  while no thread is runnable or stopped and none waits its turn (a qemu token,
  a jobserver slot, cargo's build directory lock): `stalled`, killed, red,
  with what each process blocks in (state, wchan, syscall, the fd's target).
- **Wall backstop**, wide (step 24 h, run 6 h, case 2 h; `EIDOS_GATE_STEP_WALL`,
  `EIDOS_GATE_RUN_WALL`): when it fires the case is classed `slow` (CPU near its
  bound), `stalled` (CPU flat) or `starved` (runnable, not given the CPU). All
  three are red, named with the CPU the case got, its wall time and its bound;
  nothing reruns, and only green runs are recorded.

A case's tree must be gone when it ends: leftovers are killed and named (a
warning). Only processes of the case's own tree are ever signalled.

The gate runs beside other work on the machine through `scripts/nice-run.sh`:

```
systemd-run --user --scope -q -p CPUWeight=100 -p MemoryMax=8G -p MemorySwapMax=0 \
    taskset -c 6-31 nice -n 19 ionice -c 3 env CARGO_BUILD_JOBS=6 scripts/gate.sh
```

At most 6 build jobs, one build at a time: the machine is shared with other
sessions and the user's desktop. CPU weight 100 (the default) with nice 19
and the idle I/O class inside the scope is what heavy work on this machine
runs at: `nice` only orders processes within
one cgroup and every scope is its own cgroup, so between scopes the weight
decides the share, and one weight for all keeps any dep from starving
another's runs. Wall time still varies with the load; the bounds above use CPU
time and progress only.

Logs: every gate writes its own directory under `EIDOS_GATE_LOGS` (default
`$EIDOS_AREA/logs/gate`, `/mnt/nvme-wd/agy/target/eidos/logs/gate`), never a
temporary or session directory, so a landed gate's logs can always be checked
again by their end markers.

The working area (`EIDOS_AREA`, default `/mnt/nvme-wd/agy/target/eidos`) is
the one warm build output itself: `CARGO_TARGET_DIR` and the emulated lanes'
`EIDOS_LANES_TARGET_DIR` both default to it, and the gate's checkout, cargo
home and logs sit in it beside cargo's directories. A whole `cargo clean`
would remove them with the build output, so clean with `-p`.

## A known red stops the gate

Every step's outcome (`ok`, `slow`, `stalled`, `starved`, `exit N`) is kept
in `steps.tsv` in the gate records. A step that fails the same way as the
last time it ran stops the gate there: the steps still to come print
`NOT RUN (gate stopped: ...)`, any step running beside it is stopped, and the
gate ends red with a `STOPPING:` line that names the step, the failure and
when it last failed. A second long run is never spent on a red that is
already known; fix the cause, or run that step alone (`--only`) to check it.
A step stopped this way keeps its last real outcome.

## A pass carried over a rebase

A pass tested on an older base stands on the rebased tree only when the
upstream commits change nothing its lanes read (`carried_inputs` in
`scripts/gate.py`). The lanes read the crates the change touches, every crate
that depends on one of those, everything any of these builds from, and any crate
whose files their sources name by path; and, whatever the change, the
manifests, the lock file, the toolchain, build scripts and every file outside
`crates/`. Anything else is refused: rerun the gate on the rebased tree. A change
that itself touches a file outside `crates/` or a manifest carries nothing. When
a pass does carry, the text checks run again on the pushed tree.

## Reuse

Each emulated test run (one crate's tests or doctests on one qemu CPU) has a
content key over everything its result depends on: the built binaries and
libraries, the files it can read, the environment, the CPU and the tools
(`scripts/gate_keys.py`), and what runs and judges it: the emulator wrappers,
the case runner `scripts/gate_case.py` (its bounds, stall and starved rules)
and the stall and wall backstop each case gets. The gate's selection and
reports (`gate.py`), the lane script's plumbing and the key code do not change
a run's result and are not keyed; the key format carries a version that
changes whenever what a key covers changes. A run whose key equals a green run's is reported
`REUSED` and not run again. A crate's own runs rerun whenever any file in its
directory changes; other crates reuse when their binaries come out byte-identical
(an rvv-only edit leaves the armv7 binaries of its dependents unchanged). A
failed run records nothing.

Every gate runs in one checkout, `$EIDOS_AREA/wt/gate` (`EIDOS_GATE_CHECKOUT`
names another), whichever worktree starts it. Binaries hold their source
path, so before this a gate in a new worktree rebuilt every crate and matched
no saved run. `scripts/gate.sh` commits the worktree's tree as the gate sees
it (uncommitted and untracked files included) on top of `HEAD`, checks that
commit out in the gate checkout, where git writes only the files that
changed, and runs the gate there. Your worktree is not touched; `--dry-run`,
`--trailer` and `verify-push` stay where they are.

One gate runs at a time: the gate holds `wt/gate.lock` (its pid, start time,
tree and source) for the whole run. A second gate refuses while the holder
lives, and a lock whose holder is gone is reported as stale and left in
place: check what that gate was doing, then remove the file by hand. A gate
also refuses when the checkout has local changes or untracked files, which a
checkout would carry into the gated tree.

The gate has its own cargo home, `$EIDOS_AREA/cache/cargo-home`
(`EIDOS_CARGO_HOME`; `scripts/setup-workarea.sh` makes it offline, with no
automatic cleaning) and never uses `~/.cargo`. Before anything runs,
`scripts/cargo-home.sh fetch` fills it with `cargo fetch --locked` from every
committed `Cargo.lock` and writes a record to `$EIDOS_GATE_LOGS/fetch-*.log`:
each lock file's sha256, the sources, the crate count and a sha256 over the
crate files' sums. A failed fetch runs nothing. `cargo vendor` then puts every
dependency's sources at one path, `cargo-home/vendor` (again only when the
fetch changed), and the gate runs offline in homes that hold only a
`config.toml` replacing every source with that path: `cargo-home/build` for
the builds, and one of `cargo-home/runs/sN` for each emulated run side by side.
Cargo takes the package cache's lock even offline, so runs side by side in one
home wait on each other; and cargo fingerprints a dependency by the absolute
path of its sources, so a run whose home put the sources elsewhere (a copy of
the home) would rebuild every dependency the build compiled. The same
`config.toml` remaps the home's path to `cargo-home` in everything rustc writes
(`--remap-path-prefix` in `build.rustflags`; `trim-paths` is unstable on the
pinned toolchain), so binaries name a dependency's sources as
`cargo-home/vendor/...` and the gate's shipped builds and every other build in
these homes take the same flags (`step:shipped-paths`). Which home a run uses is not a key input (`CARGO_HOME`,
`EIDOS_CARGO_HOME`, `EIDOS_CARGO_RUN_HOMES`); the sources are the lock files',
and what is built from them is keyed by content.

## Records

Records live in `EIDOS_GATE_RECORDS` (default `~/.local/state/eidos-gate`). A
green run prints the trailers to commit with (`scripts/gate.sh --trailer`
prints them again):

```
Gate-Lanes: host:checks=passed host:main=passed ... rvv:voff=not-run(behind)
Gate-Tree: <tree id>
```

A run is green only when every lane the change touches (the file-based
selection) passed. A touched lane that failed to build, failed, or did not run
(dropped, left out by `--only`) makes the run red, and a red run prints no
trailers: a lane that does not run is red, not absent. Lanes the change does
not touch may stay behind (`not-run(behind)`, `not-run(compiled-only)`).

The push check (`python3 scripts/gate.py verify-push`) refuses a tip without
them, with trailers that differ from the green record of their tree, with a
record that leaves a touched lane unpassed, or with a tree that differs from
the tested one other than by files `origin/dev` moved and the change did not
touch (a record copied onto newer code is stale and refused).

`git push` runs it: `scripts/hooks/pre-push`, which
`scripts/setup-workarea.sh` installs as `core.hooksPath`, runs
`verify-push` for every ref pushed to `dev` or `main` and refuses the push
(and any deletion of either) when it fails. Other branches push unchecked.
From 2026-11-26 to 2026-12-10 no push went through this check and 232
first-parent commits on `dev` landed without trailers; the full run of
2026-12-10 covers them.

## Behind, catch-up, release

`scripts/lanes-behind.sh` prints, per variant, the last commit it passed at.
`scripts/gate.sh --catch-up` (on a clean checkout of `origin/next`, when no
landing runs) runs the behind variants there; a red one is bisected over its
behind range and blocked until a gate passes it.

`scripts/release-check.sh COMMIT` refuses unless every variant passed at
exactly that commit. It is part of the release tagging step and never runs a
gate itself.
